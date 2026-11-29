// SPDX-License-Identifier: LGPL-2.1-or-later
//! One source line list rendered at many independent transforms on the GPU.
use crate::Camera;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct View { matrix: [[f32; 4]; 4], color: [f32; 4] }

pub struct InstancedWireBatch {
    device: wgpu::Device,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    vertices: Option<wgpu::Buffer>,
    instances: Option<wgpu::Buffer>,
    vertex_count: u32,
    instance_count: u32,
    bytes: u64,
    depth_attachment: bool,
}

/// A per-view camera binding; keep this alive through the submitted paint pass.
pub struct InstancedWireView { uniform: wgpu::Buffer, bind: wgpu::BindGroup }
impl InstancedWireView { pub fn buffer(&self) -> &wgpu::Buffer { &self.uniform } }

impl InstancedWireBatch {
    pub fn new(device: wgpu::Device, samples: u32) -> Self {
        Self::with_target(device, samples, wgpu::TextureFormat::Rgba8Unorm, true)
    }

    /// Pipeline for a depthless UI paint pass, using that pass's actual format.
    pub fn for_ui(device: wgpu::Device, samples: u32, format: wgpu::TextureFormat) -> Self {
        Self::with_target(device, samples, format, false)
    }

    fn with_target(device: wgpu::Device, samples: u32, format: wgpu::TextureFormat, depth_attachment: bool) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("instanced preview wires"),
            source: wgpu::ShaderSource::Wgsl(r#"
                struct View { matrix: mat4x4<f32>, color: vec4<f32> };
                @group(0) @binding(0) var<uniform> view: View;
                struct Vertex { @location(0) position: vec3<f32>,
                    @location(1) m0: vec4<f32>, @location(2) m1: vec4<f32>,
                    @location(3) m2: vec4<f32>, @location(4) m3: vec4<f32> };
                @vertex fn vs_main(input: Vertex) -> @builtin(position) vec4<f32> {
                    let model = mat4x4<f32>(input.m0, input.m1, input.m2, input.m3);
                    return view.matrix * model * vec4<f32>(input.position, 1.0);
                }
                @fragment fn fs_main() -> @location(0) vec4<f32> { return view.color; }
            "#.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("instanced preview view"), entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0, visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("instanced preview wires"), bind_group_layouts: &[Some(&layout)], immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("instanced preview wires"), layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[
                Some(wgpu::VertexBufferLayout { array_stride: 12, step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 }] }),
                Some(wgpu::VertexBufferLayout { array_stride: 64, step_mode: wgpu::VertexStepMode::Instance, attributes: &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 1 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 3 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 4 },
                ] }),
            ] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::LineList, cull_mode: None, ..Default::default() },
            depth_stencil: depth_attachment.then_some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false), depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_main"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None, cache: None,
        });
        Self { device, pipeline, layout, vertices: None, instances: None, vertex_count: 0, instance_count: 0, bytes: 0, depth_attachment }
    }

    /// Upload line endpoints and row-major transforms. The caller must admit the
    /// retained and in-flight CPU/GPU allocations before calling this method.
    /// Invalid input leaves the previous batch intact.
    pub fn set(&mut self, points: &[[f32; 3]], models: &[[[f32; 4]; 4]]) -> Result<(), &'static str> {
        if points.len() % 2 != 0 || points.iter().flatten().any(|v| !v.is_finite())
            || models.iter().flatten().flatten().any(|v| !v.is_finite()) { return Err("invalid instanced wire data"); }
        let vertex_count = u32::try_from(points.len()).map_err(|_| "wire vertex count")?;
        let instance_count = u32::try_from(models.len()).map_err(|_| "wire instance count")?;
        let vertex_bytes = (points.len() as u64).checked_mul(12).ok_or("wire vertex size")?;
        let instance_bytes = (models.len() as u64).checked_mul(64).ok_or("wire instance size")?;
        let bytes = vertex_bytes.checked_add(instance_bytes).ok_or("wire buffer size")?;
        if vertex_bytes > self.device.limits().max_buffer_size || instance_bytes > self.device.limits().max_buffer_size {
            return Err("wire buffer exceeds device limit");
        }
        if points.is_empty() || models.is_empty() {
            self.vertices = None; self.instances = None; self.vertex_count = 0; self.instance_count = 0; self.bytes = 0;
            return Ok(());
        }
        let mut columns: Vec<[[f32; 4]; 4]> = Vec::new();
        columns.try_reserve_exact(models.len()).map_err(|_| "wire transform allocation")?;
        columns.extend(models.iter().map(|matrix|
            std::array::from_fn(|col| std::array::from_fn(|row| matrix[row][col]))));
        let vertices = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("preview source wires"),
            contents: bytemuck::cast_slice(points), usage: wgpu::BufferUsages::VERTEX });
        let instances = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("preview wire transforms"),
            contents: bytemuck::cast_slice(&columns), usage: wgpu::BufferUsages::VERTEX });
        self.vertices = Some(vertices); self.instances = Some(instances);
        self.vertex_count = vertex_count; self.instance_count = instance_count;
        self.bytes = bytes;
        Ok(())
    }

    pub fn gpu_buffer_bytes(&self) -> u64 { self.bytes }
    pub fn counts(&self) -> (u32, u32) { (self.vertex_count, self.instance_count) }
    pub fn buffers(&self) -> impl Iterator<Item = &wgpu::Buffer> { self.vertices.iter().chain(self.instances.iter()) }

    /// Start another source group using the same pipeline and bind-group layout.
    pub fn fork_empty(&self) -> Self {
        Self { device: self.device.clone(), pipeline: self.pipeline.clone(), layout: self.layout.clone(),
            vertices: None, instances: None, vertex_count: 0, instance_count: 0, bytes: 0,
            depth_attachment: self.depth_attachment }
    }

    pub fn prepare_view(&self, camera: Camera, width: u32, height: u32, color: [f32; 4]) -> Option<InstancedWireView> {
        if width == 0 || height == 0 || color.iter().any(|v| !v.is_finite()) { return None; }
        let matrix = camera.view_projection(width as f32 / height as f32);
        let view = View { matrix: std::array::from_fn(|col| std::array::from_fn(|row| matrix[col * 4 + row])), color };
        let uniform = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("preview wire camera"),
            contents: bytemuck::bytes_of(&view), usage: wgpu::BufferUsages::UNIFORM });
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("preview wire camera"), layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }] });
        Some(InstancedWireView { uniform, bind })
    }

    /// Draw into an existing compatible pass; callers own resource lifetime.
    pub fn paint(&self, pass: &mut wgpu::RenderPass<'_>, view: &InstancedWireView) -> bool {
        let (Some(vertices), Some(instances)) = (self.vertices.as_ref(), self.instances.as_ref()) else { return false };
        pass.set_pipeline(&self.pipeline); pass.set_bind_group(0, &view.bind, &[]);
        pass.set_vertex_buffer(0, vertices.slice(..)); pass.set_vertex_buffer(1, instances.slice(..));
        pass.draw(0..self.vertex_count, 0..self.instance_count);
        true
    }

    /// Encode an on-top pass. Retain the returned view buffer with the submitted frame.
    #[allow(clippy::too_many_arguments)]
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder, colour: &wgpu::TextureView,
        resolve: Option<&wgpu::TextureView>, depth: &wgpu::TextureView, camera: Camera,
        width: u32, height: u32, color: [f32; 4]) -> Option<wgpu::Buffer> {
        if !self.depth_attachment || self.vertices.is_none() || self.instances.is_none() { return None; }
        let view = self.prepare_view(camera, width, height, color)?;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("instanced preview wires"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: colour, depth_slice: None, resolve_target: resolve,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
            self.paint(&mut pass, &view);
        }
        Some(view.uniform)
    }
}
