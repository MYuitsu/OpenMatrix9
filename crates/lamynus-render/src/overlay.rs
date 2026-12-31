//! GPU lines and point markers: the grid, curves and points of a viewport, drawn with depth testing so
//! the scene occludes them exactly like the meshes.
//!
//! The CPU painter used to draw these with egui, which cannot depth-test against the GPU meshes, so the
//! grid showed through solid objects. This pass shares the depth buffer with [`crate::scene::SceneBatch`]
//! and therefore sits behind the same geometry.
//!
//! A point is drawn as three short world-space crosses, sized from the camera so it stays about the same
//! number of pixels at any zoom; a 1-pixel point primitive would disappear on a high-DPI screen.

use crate::Camera;

/// One vertex of the line list.
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct LineVertex {
    position: [f32; 3],
    colour: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    view_projection: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    depth_plane: [f32; 4],
    viewport: [f32; 2],
    padding: [f32; 2],
}

/// A line list that is rebuilt whenever the scene or the view changes.
pub struct OverlayBatch {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    wire_pipeline: Option<wgpu::RenderPipeline>,
    grid_pipeline: Option<wgpu::RenderPipeline>,
    samples: u32,
    bind_layout: wgpu::BindGroupLayout,
    upload_cursor: usize,
    batch: LineBatch,
    /// Line vertices split across buffers; a single large scene overflowed the 256 MB buffer cap.
    buffers: Vec<wgpu::Buffer>,
    counts: Vec<u32>,
    model: [[f32; 4]; 4],
    on_top: bool,
    // Repeated shaded edges append transform/tint rows and an edge index buffer.
    occurrences: Vec<[[f32; 4]; 4]>,
    edge_indices: Vec<[u32; 2]>,
    index_count: u32,
    repeated: u32,
}

impl OverlayBatch {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        Self::with_samples(device, queue, 1)
    }

    /// A line pass whose pipeline matches a multisampled colour/depth pair: the grid is one pixel wide, so
    /// multisampling is what turns its diagonal edges into partial coverage instead of a staircase.
    pub fn with_samples(device: wgpu::Device, queue: wgpu::Queue, samples: u32) -> Self {
        Self::with_depth_mode(device, queue, samples, false)
    }

    /// A selection-only pass that remains visible through the selected solid.
    pub fn on_top(device: wgpu::Device, queue: wgpu::Queue, samples: u32) -> Self {
        Self::with_depth_mode(device, queue, samples, true)
    }

    fn with_depth_mode(
        device: wgpu::Device,
        queue: wgpu::Queue,
        samples: u32,
        on_top: bool,
    ) -> Self {
        Self::make(device, queue, samples, on_top, 0)
    }

    /// One local line list, with a world transform and tint for each occurrence.
    /// Only the shaded line pass uses this layout. The wireframe pass needs
    /// world-space endpoints for its screen-space width and depth computation.
    pub fn repeated_edges(
        device: wgpu::Device, queue: wgpu::Queue, samples: u32,
        vertices: &[[f64; 3]], edges: &[[u32; 2]], occurrences: Vec<[[f32; 4]; 4]>,
    ) -> Option<Self> {
        let limit = device.limits().max_buffer_size as usize;
        // A template fits in one vertex chunk. Larger meshes use the
        // ordinary split-buffer path. Validate before creating GPU resources.
        if occurrences.is_empty() || edges.is_empty() || vertices.len() > 262_144
            || std::mem::size_of_val(edges) > limit
            || std::mem::size_of_val(occurrences.as_slice()) > limit
            || edges.iter().flatten().any(|&i| i as usize >= vertices.len()) {
            return None;
        }
        let mut out = Self::make(device, queue, samples, false, occurrences.len().try_into().ok()?);
        out.batch.vertices.extend(vertices.iter().map(|p| LineVertex {
            position: p.map(|v| v as f32), colour: [1.; 4],
        }));
        out.index_count = edges.len().checked_mul(2)?.try_into().ok()?;
        out.edge_indices = edges.to_vec();
        out.occurrences = occurrences;
        Some(out)
    }

    fn make(device: wgpu::Device, queue: wgpu::Queue, samples: u32, on_top: bool, repeated: u32) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("overlay lines"),
            source: wgpu::ShaderSource::Wgsl(
                r#"
                struct Uniforms { view_projection: mat4x4<f32>, model: mat4x4<f32> };
                @group(0) @binding(0) var<uniform> uniforms: Uniforms;

                struct VertexIn {
                    @location(0) position: vec3<f32>,
                    @location(1) colour: vec4<f32>,
                };
                struct VertexOut {
                    @builtin(position) clip: vec4<f32>,
                    @location(0) colour: vec4<f32>,
                };

                @vertex
                fn vs_main(input: VertexIn) -> VertexOut {
                    var out: VertexOut;
                    out.clip = uniforms.view_projection * uniforms.model * vec4<f32>(input.position, 1.0);
                    if input.colour.a == -1.0 { out.clip.z = -out.clip.w; }
                    out.colour = input.colour;
                    out.colour.a = select(input.colour.a, 1.0, input.colour.a < 0.0);
                    return out;
                }

                @vertex
                fn vs_repeat(input: VertexIn, @location(2) x: vec4<f32>, @location(3) y: vec4<f32>,
                             @location(4) z: vec4<f32>, @location(5) tint: vec4<f32>) -> VertexOut {
                    let p = vec4<f32>(input.position, 1.0);
                    let world = vec4<f32>(dot(x, p), dot(y, p), dot(z, p), 1.0);
                    return VertexOut(uniforms.view_projection * uniforms.model * world, tint);
                }

                @fragment
                fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
                    return input.colour;
                }
                "#
                .into(),
            ),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("overlay layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("overlay"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("overlay"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(if repeated == 0 { "vs_main" } else { "vs_repeat" }),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<LineVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 12,
                            shader_location: 1,
                        },
                    ],
                }), (repeated != 0).then_some(wgpu::VertexBufferLayout {
                    array_stride: 64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4],
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(if on_top {
                    wgpu::CompareFunction::Always
                } else {
                    wgpu::CompareFunction::LessEqual
                }),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: samples,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            device,
            queue,
            pipeline,
            wire_pipeline: None,
            grid_pipeline: None,
            occurrences: Vec::new(),
            edge_indices: Vec::new(),
            index_count: 0,
            repeated,
            samples,
            bind_layout: layout,
            upload_cursor: 0,
            batch: LineBatch::default(),
            buffers: Vec::new(),
            counts: Vec::new(),
            on_top,
            model: [
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    /// The pure geometry of the frame.
    pub fn batch(&mut self) -> &mut LineBatch {
        &mut self.batch
    }

    /// Drops every line, before rebuilding for the current frame.
    pub fn clear(&mut self) {
        self.batch.clear();
    }

    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], colour: [f32; 4]) {
        self.batch.line(a, b, colour);
    }

    /// Grid segments are a contiguous prefix, outside model wire depth bounds.
    pub fn grid_line(&mut self, a: [f64; 3], b: [f64; 3], colour: [f32; 4]) {
        debug_assert_eq!(self.batch.grid_end, self.batch.vertices.len());
        self.batch.line(a, b, colour);
        self.batch.grid_end += 2;
    }

    /// Thin surface isocurve drawn only by the Wireframe pass.
    pub fn isocurve(&mut self, a: [f64; 3], b: [f64; 3], mut colour: [f32; 4]) {
        colour[3] = -1.0;
        self.wire(a, b, colour);
    }

    /// The kernel's default plane frame is used in Shaded. Wireframe supplies
    /// the gem's authored facet frame in its place.
    pub fn shaded_isocurve(&mut self, a: [f64; 3], b: [f64; 3], mut colour: [f32; 4]) {
        colour[3] = -2.0;
        self.wire(a,b,colour);
    }

    /// Mark only model curves, edges and surface guides for Wireframe styling.
    pub fn wire(&mut self, a: [f64; 3], b: [f64; 3], colour: [f32; 4]) {
        let start = self.batch.vertices.len();
        self.batch.line(a, b, colour);
        if let Some(last) = self.batch.wires.last_mut()
            && last.end == start
        {
            last.end += 2;
        } else {
            self.batch.wires.push(start..start + 2);
        }
        let bounds = self.batch.wire_bounds.get_or_insert([a, a]);
        for i in 0..3 {
            bounds[0][i] = bounds[0][i].min(a[i]).min(b[i]);
            bounds[1][i] = bounds[1][i].max(a[i]).max(b[i]);
        }
    }

    /// Normalize depth over visible model-wire bounds, including the live preview transform.
    pub fn wire_depth_plane<'a>(
        camera: Camera,
        batches: impl IntoIterator<Item = &'a Self>,
    ) -> [f32; 4] {
        let direction = crate::normalize(crate::sub(camera.target, camera.eye));
        let mut near = f64::INFINITY;
        let mut far = f64::NEG_INFINITY;
        for batch in batches {
            let Some([min, max]) = batch.batch.wire_bounds else {
                continue;
            };
            let project_column = |col: usize| {
                (0..3)
                    .map(|i| f64::from(direction[i]) * f64::from(batch.model[col][i]))
                    .sum::<f64>()
            };
            let mut range = [project_column(3); 2];
            for i in 0..3 {
                let axis = project_column(i);
                range[0] += (min[i] * axis).min(max[i] * axis);
                range[1] += (min[i] * axis).max(max[i] * axis);
            }
            near = near.min(range[0]);
            far = far.max(range[1]);
        }
        let eye = f64::from(crate::dot(camera.eye, direction));
        near = near.max(eye + f64::from(camera.near));
        far = far.min(eye + f64::from(camera.far));
        let span = far - near;
        if span <= 1e-6 * near.abs().max(far.abs()).max(1.) {
            return [0., 0., 0., 0.5];
        }
        let axis = direction.map(|v| (f64::from(v) / span) as f32);
        [axis[0], axis[1], axis[2], (-near / span) as f32]
    }

    pub fn point(&mut self, point: [f64; 3], size: f64, colour: [f32; 4]) {
        self.batch.point(point, size, colour);
    }

    pub fn is_empty(&self) -> bool {
        self.batch.is_empty() && self.counts.iter().all(|n| *n == 0)
    }

    pub fn line_count(&self) -> usize {
        self.batch.line_count()
    }
    /// Share resident vertex buffers with a different MSAA pipeline. CPU staging is not duplicated.
    pub fn fork_samples(&self, samples: u32) -> Self {
        self.fork_samples_task(samples)()
    }
    pub fn fork_samples_task(&self, samples: u32) -> Box<dyn FnOnce() -> Self + Send> {
        assert_eq!(
            self.pending_upload_bytes(),
            0,
            "fork requires resident source"
        );
        let device = self.device.clone();
        let queue = self.queue.clone();
        let buffers = self.buffers.clone();
        let counts = self.counts.clone();
        let model = self.model;
        let on_top = self.on_top;
        let repeated = self.repeated;
        let index_count = self.index_count;
        let grid_end = self.batch.grid_end;
        let wires = self.batch.wires.clone();
        let bounds = self.batch.wire_bounds;
        Box::new(move || {
            let mut fork = Self::make(device, queue, samples, on_top, repeated);
            fork.index_count = index_count;
            fork.buffers = buffers;
            fork.counts = counts;
            fork.model = model;
            fork.batch.grid_end = grid_end;
            fork.batch.wires = wires;
            fork.batch.wire_bounds = bounds;
            fork.prepare_wire_pipeline();
            fork
        })
    }
    /// An affine drag updates uniforms while retaining the uploaded line geometry.
    pub fn set_transform(&mut self, row_major: [[f32; 4]; 4]) {
        self.model =
            std::array::from_fn(|column| std::array::from_fn(|row| row_major[row][column]));
    }

    fn prepare_wire_pipeline(&mut self) {
        let grid_needed = self.batch.grid_end > 0 && self.grid_pipeline.is_none();
        let wire_needed = !self.batch.wires.is_empty() && self.wire_pipeline.is_none();
        if !wire_needed && !grid_needed {
            return;
        }
        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("depth-cued model wires"),
                source: wgpu::ShaderSource::Wgsl(include_str!("wire.wgsl").into()),
            });
        let layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("model wires"),
                bind_group_layouts: &[Some(&self.bind_layout)],
                immediate_size: 0,
            });
        let make = |grid: bool| self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(if grid { "antialiased grid" } else { "depth-cued model wires" }),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader, entry_point: Some(if grid { "grid" } else { "wire" }), compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (2 * std::mem::size_of::<LineVertex>()) as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x3],
                })],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(!grid), depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(), bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: self.samples, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader, entry_point: Some("shade"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: grid.then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None, cache: None,
        });
        if grid_needed { self.grid_pipeline = Some(make(true)); }
        if wire_needed { self.wire_pipeline = Some(make(false)); }
    }

    /// Uploads the current lines in bounded chunks of complete segments.
    pub fn upload(&mut self) {
        self.upload_deferred();
        self.flush_uploads_budget(
            usize::MAX,
            std::time::Instant::now() + std::time::Duration::from_secs(3600),
        );
    }
    pub fn upload_deferred(&mut self) {
        self.prepare_wire_pipeline();
        self.buffers.clear();
        self.counts.clear();
        self.upload_cursor = 0;
        for chunk in self.batch.vertices.chunks(262_144) {
            self.buffers
                .push(self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("overlay vertices"),
                    size: (std::mem::size_of_val(chunk) as u64).max(48),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            self.counts.push(chunk.len() as u32);
        }
        if !self.occurrences.is_empty() && !self.counts.is_empty() {
            self.buffers.push(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("overlay occurrences"),
                size: std::mem::size_of_val(self.occurrences.as_slice()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.buffers.push(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("overlay edge indices"),
                size: std::mem::size_of_val(self.edge_indices.as_slice()) as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
    }
    pub fn pending_upload_bytes(&self) -> usize {
        (std::mem::size_of_val(self.batch.vertices.as_slice())
            + std::mem::size_of_val(self.occurrences.as_slice())
            + std::mem::size_of_val(self.edge_indices.as_slice())).saturating_sub(self.upload_cursor)
    }
    /// Allocated sizes of the currently held GPU vertex buffers.
    pub fn gpu_buffer_capacity_bytes(&self) -> u64 {
        self.buffers
            .iter()
            .fold(0u64, |total, buffer| total.saturating_add(buffer.size()))
    }
    /// Actual vertex-buffer handles held by this batch, for opt-in GPU diagnostics.
    pub fn gpu_buffer_handles(&self) -> &[wgpu::Buffer] {
        &self.buffers
    }
    pub fn flush_uploads_budget(
        &mut self,
        max_bytes: usize,
        deadline: std::time::Instant,
    ) -> usize {
        let bytes: &[u8] = bytemuck::cast_slice(&self.batch.vertices);
        let initial = self.upload_cursor;
        let chunk_bytes = 262_144 * std::mem::size_of::<crate::overlay::LineVertex>();
        while self.upload_cursor < bytes.len()
            && self.upload_cursor - initial + 4 <= max_bytes
            && std::time::Instant::now() < deadline
        {
            let index = self.upload_cursor / chunk_bytes;
            let offset = self.upload_cursor % chunk_bytes;
            let n = (bytes.len() - self.upload_cursor)
                .min(chunk_bytes - offset)
                .min(max_bytes - (self.upload_cursor - initial))
                .min(1 << 20)
                / 4
                * 4;
            if n == 0 {
                break;
            }
            self.queue.write_buffer(
                &self.buffers[index],
                offset as u64,
                &bytes[self.upload_cursor..self.upload_cursor + n],
            );
            self.upload_cursor += n;
        }
        let rows: &[u8] = bytemuck::cast_slice(&self.occurrences);
        while self.upload_cursor >= bytes.len() && self.pending_upload_bytes() >= 4
            && self.upload_cursor - initial + 4 <= max_bytes && std::time::Instant::now() < deadline
        {
            let offset = self.upload_cursor - bytes.len();
            let (data, slot, offset) = if offset < rows.len() {
                (rows, self.counts.len(), offset)
            } else {
                (bytemuck::cast_slice(&self.edge_indices), self.counts.len()+1, offset-rows.len())
            };
            let n = (data.len() - offset).min(max_bytes - (self.upload_cursor - initial)).min(1 << 20) / 4 * 4;
            self.queue.write_buffer(&self.buffers[slot], offset as u64, &data[offset..offset+n]);
            self.upload_cursor += n;
        }
        self.upload_cursor - initial
    }

    /// Draws the lines into an existing pass that already holds the meshes' depth.
    pub fn render(
        &mut self,
        colour_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: Camera,
        width: u32,
        height: u32,
    ) {
        self.render_pass(colour_view, None, depth_view, camera, width, height);
    }

    /// Draws into a multisampled colour attachment and resolves it into `resolve_view`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_resolved(
        &mut self,
        colour_view: &wgpu::TextureView,
        resolve_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: Camera,
        width: u32,
        height: u32,
    ) {
        self.render_pass(
            colour_view,
            Some(resolve_view),
            depth_view,
            camera,
            width,
            height,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn render_pass(
        &mut self,
        colour_view: &wgpu::TextureView,
        resolve_view: Option<&wgpu::TextureView>,
        depth_view: &wgpu::TextureView,
        camera: Camera,
        width: u32,
        height: u32,
    ) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("overlay wrapper"),
            });
        let _ = self.encode_pass(
            &mut encoder,
            colour_view,
            resolve_view,
            depth_view,
            camera,
            width,
            height,
        );
        self.queue.submit([encoder.finish()]);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn encode_pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        colour_view: &wgpu::TextureView,
        resolve_view: Option<&wgpu::TextureView>,
        depth_view: &wgpu::TextureView,
        camera: Camera,
        width: u32,
        height: u32,
    ) -> Option<wgpu::Buffer> {
        self.encode_wires(
            encoder,
            colour_view,
            resolve_view,
            depth_view,
            camera,
            width,
            height,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn encode_wires(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        colour_view: &wgpu::TextureView,
        resolve_view: Option<&wgpu::TextureView>,
        depth_view: &wgpu::TextureView,
        camera: Camera,
        width: u32,
        height: u32,
        depth_plane: Option<[f32; 4]>,
    ) -> Option<wgpu::Buffer> {
        self.flush_uploads_budget(
            usize::MAX,
            std::time::Instant::now() + std::time::Duration::from_secs(3600),
        );
        if self.buffers.is_empty() {
            return None;
        }
        let uniforms = Uniforms {
            view_projection: matrix_to_columns(
                camera.view_projection(width as f32 / height.max(1) as f32),
            ),
            model: self.model,
            depth_plane: depth_plane.unwrap_or_default(),
            viewport: [width as f32, height as f32],
            padding: [0.; 2],
        };
        use wgpu::util::DeviceExt;
        let buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("view overlay snapshot"),
                contents: bytemuck::bytes_of(&uniforms),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("view overlay snapshot"),
            layout: &self.bind_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("overlay"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: colour_view,
                    depth_slice: None,
                    resolve_target: resolve_view,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &bind_group, &[]);
            let mut base = 0;
            for (buffer, count) in self.buffers.iter().zip(self.counts.iter()) {
                pass.set_vertex_buffer(0, buffer.slice(..));
                let end = base + *count as usize;
                let mut cursor = base;
                if base < self.batch.grid_end && let Some(grid) = &self.grid_pipeline {
                    cursor = self.batch.grid_end.min(end);
                    pass.set_pipeline(grid);
                    pass.draw(0..4, 0..((cursor - base) / 2) as u32);
                }
                if let (Some(_), Some(wire)) = (depth_plane, &self.wire_pipeline) {
                    let first = self.batch.wires.partition_point(|run| run.end <= base);
                    for run in self.batch.wires[first..]
                        .iter()
                        .take_while(|run| run.start < end)
                    {
                        let start = run.start.max(base);
                        if cursor < start {
                            pass.set_pipeline(&self.pipeline);
                            pass.draw((cursor - base) as u32..(start - base) as u32, 0..1);
                        }
                        cursor = run.end.min(end);
                        pass.set_pipeline(wire);
                        pass.draw(
                            0..4,
                            ((start - base) / 2) as u32..((cursor - base) / 2) as u32,
                        );
                    }
                }
                if cursor < end {
                    pass.set_pipeline(&self.pipeline);
                    if self.repeated > 0 {
                        pass.set_vertex_buffer(1, self.buffers[self.counts.len()].slice(..));
                        pass.set_index_buffer(self.buffers[self.counts.len()+1].slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..self.index_count, 0, 0..self.repeated);
                    } else {
                        pass.draw((cursor - base) as u32..*count, 0..1);
                    }
                }
                base = end;
            }
        }
        Some(buffer)
    }
}

fn matrix_to_columns(matrix: [f32; 16]) -> [[f32; 4]; 4] {
    [
        [matrix[0], matrix[1], matrix[2], matrix[3]],
        [matrix[4], matrix[5], matrix[6], matrix[7]],
        [matrix[8], matrix[9], matrix[10], matrix[11]],
        [matrix[12], matrix[13], matrix[14], matrix[15]],
    ]
}

/// The lines of one frame, without any GPU object: this is what the tests exercise.
#[derive(Default)]
pub struct LineBatch {
    grid_end: usize,
    vertices: Vec<LineVertex>,
    wires: Vec<std::ops::Range<usize>>,
    wire_bounds: Option<[[f64; 3]; 2]>,
}

impl LineBatch {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.wires.clear();
        self.grid_end = 0;
        self.wire_bounds = None;
    }

    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], colour: [f32; 4]) {
        self.vertices.push(LineVertex {
            position: [a[0] as f32, a[1] as f32, a[2] as f32],
            colour,
        });
        self.vertices.push(LineVertex {
            position: [b[0] as f32, b[1] as f32, b[2] as f32],
            colour,
        });
    }

    /// A point marker: three short crosses around `point`.
    pub fn point(&mut self, point: [f64; 3], size: f64, colour: [f32; 4]) {
        for axis in 0..3 {
            let mut a = point;
            let mut b = point;
            a[axis] -= size;
            b[axis] += size;
            self.line(a, b, colour);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    pub fn line_count(&self) -> usize {
        self.vertices.len() / 2
    }

    #[cfg(test)]
    fn positions(&self) -> Vec<[f32; 3]> {
        self.vertices.iter().map(|vertex| vertex.position).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_three_crosses_centred_on_it() {
        let mut batch = LineBatch::default();
        batch.point([1.0, 2.0, 3.0], 0.5, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(batch.line_count(), 3);
        let positions = batch.positions();
        assert_eq!(positions[0], [0.5, 2.0, 3.0]);
        assert_eq!(positions[1], [1.5, 2.0, 3.0]);
        // The second axis row starts at vertex 2: y -/+ around the point.
        assert_eq!(positions[2], [1.0, 1.5, 3.0]);
        assert_eq!(positions[3], [1.0, 2.5, 3.0]);
    }

    #[test]
    fn clearing_drops_every_line() {
        let mut batch = LineBatch::default();
        batch.line([0.0; 3], [1.0; 3], [1.0; 4]);
        assert_eq!(batch.line_count(), 1);
        batch.clear();
        assert!(batch.is_empty());
    }
}
