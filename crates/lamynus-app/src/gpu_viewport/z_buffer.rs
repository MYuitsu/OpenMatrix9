// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 1 p.104. Reduce the visible depth range on the GPU. No readback or second scene.
use super::{Camera, wgpu};
use wgpu::util::DeviceExt;

pub(super) struct Pass {
    multisampled: bool,
    bounds: wgpu::ComputePipeline,
    shade: wgpu::RenderPipeline,
}

const SINGLE: &str = r#"
@group(0) @binding(0) var depth: texture_depth_2d;
fn pixel(p: vec2i) -> f32 { return textureLoad(depth,p,0); }
"#;
const MSAA: &str = r#"
@group(0) @binding(0) var depth: texture_depth_multisampled_2d;
fn pixel(p: vec2i) -> f32 {
    var z=1.0;
    for (var i=0u; i<textureNumSamples(depth); i++) {
        z=min(z,textureLoad(depth,p,i32(i)));
    }
    return z;
}
"#;
const BOUNDS: &str = r#"
@group(0) @binding(1) var<storage,read_write> extrema: array<atomic<u32>,4>;
var<workgroup> lo: atomic<u32>;
var<workgroup> hi: atomic<u32>;
@compute @workgroup_size(8,8)
fn range_main(@builtin(global_invocation_id) p:vec3u,@builtin(local_invocation_index) idx:u32){
    if idx==0u {atomicStore(&lo,bitcast<u32>(1.0));}
    workgroupBarrier();
    if all(p.xy<textureDimensions(depth)) {
        let z=pixel(vec2i(p.xy));
        if z<1.0 {
            atomicMin(&lo,bitcast<u32>(z));
            atomicMax(&hi,bitcast<u32>(z));
        }
    }
    workgroupBarrier();
    if idx==0u {
        atomicMin(&extrema[0],atomicLoad(&lo));
        atomicMax(&extrema[1],atomicLoad(&hi));
    }
}
"#;
const TRIANGLE: &str = r#"
@vertex fn screen(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
    return vec4f(f32((i<<1u)&2u)*2.0-1.0,f32(i&2u)*2.0-1.0,0.0,1.0);
}
"#;
const SHADE: &str = r#"
@group(0) @binding(1) var<storage,read> bounds:vec4f;
@fragment fn shade(@builtin(position) p:vec4f)->@location(0) vec4f{
    let z=pixel(vec2i(p.xy));
    if z>=1.0 {return vec4f(0.,0.,0.,1.);}
    let a=bounds.x;
    let b=bounds.y;
    if b<=a {return vec4f(1.);}
    var level=(b-z)/(b-a);
    // Perspective depth is affine in reciprocal distance. Use differences of
    // depth values directly to preserve precision when both are near 1.
    if bounds.z>0.0 {
        let n=bounds.z;
        let f=bounds.w;
        level*=((1.0-a)*f+a*n)/((1.0-z)*f+z*n);
    }
    // Explicit round-half-up keeps mid-grey stable across UNORM conversions.
    let grey=floor(255.0*clamp(level,0.,1.)+0.5)/255.0;
    return vec4f(vec3f(grey),1.);
}
"#;
fn shader(device: &wgpu::Device, src: String) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Lamynus Z Buffer"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    })
}
impl Pass {
    fn new(device: &wgpu::Device, multisampled: bool) -> Self {
        let src = if multisampled { MSAA } else { SINGLE };
        let compute = shader(device, [src, BOUNDS].concat());
        let bounds = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Lamynus visible depth range"),
            layout: None,
            module: &compute,
            entry_point: Some("range_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let module = shader(device, [src, TRIANGLE, SHADE].concat());
        let shade = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Lamynus grey depth map"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("screen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("shade"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            multisampled,
            bounds,
            shade,
        }
    }
    pub(super) fn draw(
        cache: &mut Option<Self>,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        colour: &wgpu::TextureView,
        camera: Camera,
    ) -> wgpu::Buffer {
        let multisampled = depth.texture().sample_count() > 1;
        if cache
            .as_ref()
            .is_some_and(|p| p.multisampled != multisampled)
        {
            *cache = None;
        }
        let pass = cache.get_or_insert_with(|| Self::new(device, multisampled));
        let raw = [
            1.0f32,
            0.,
            if camera.is_orthographic() {
                0.
            } else {
                camera.near
            },
            camera.far,
        ]
        .map(f32::to_le_bytes);
        let range = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Lamynus Z range"),
            contents: raw.as_flattened(),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let bind = |layout: &wgpu::BindGroupLayout| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Lamynus Z Buffer"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(depth),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: range.as_entire_binding(),
                    },
                ],
            })
        };
        {
            let group = bind(&pass.bounds.get_bind_group_layout(0));
            let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Lamynus visible depth range"),
                timestamp_writes: None,
            });
            compute.set_pipeline(&pass.bounds);
            compute.set_bind_group(0, &group, &[]);
            compute.dispatch_workgroups(
                depth.texture().width().div_ceil(8),
                depth.texture().height().div_ceil(8),
                1,
            );
        }
        {
            let group = bind(&pass.shade.get_bind_group_layout(0));
            let mut draw = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Lamynus Show Z Buffer"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: colour,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            draw.set_pipeline(&pass.shade);
            draw.set_bind_group(0, &group, &[]);
            draw.draw(0..3, 0..1);
        }
        range
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires a physical GPU"]
fn show_z_buffer_gpu_near_middle_far_occlusion() {
    use pollster::block_on;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        flags: Default::default(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: Default::default(),
    });
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .unwrap();
    assert_ne!(adapter.get_info().device_type, wgpu::DeviceType::Cpu);
    eprintln!("Z Buffer GPU {:?}", adapter.get_info().name);
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let mut cache = None;
    for samples in [1, 4] {
        let size = wgpu::Extent3d {
            width: 4,
            height: 1,
            depth_or_array_layers: 1,
        };
        let texture = |format, sample_count, extra| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
                view_formats: &[],
            })
        };
        let z = texture(
            wgpu::TextureFormat::Depth32Float,
            samples,
            wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let dest = texture(
            wgpu::TextureFormat::Rgba8Unorm,
            1,
            wgpu::TextureUsages::COPY_SRC,
        );
        let depth = z.create_view(&Default::default());
        let colour = dest.create_view(&Default::default());
        let module = shader(
            &device,
            [
                r#"
            @vertex fn screen(@builtin(vertex_index) i:u32,@builtin(instance_index) layer:u32)->@builtin(position) vec4f{
                return vec4f(f32((i<<1u)&2u)*2.0-1.0,f32(i&2u)*2.0-1.0,0.95*f32(layer),1.0);
            }
            @fragment fn test_depth(@builtin(position) p:vec4f)->@builtin(frag_depth) f32{
                if p.x>3.0 {discard;}
                if p.z>0.9 {return p.z;}
                return 0.25+0.25*floor(p.x);
            }
        "#,
            ]
            .concat(),
        );
        let fill = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("screen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("test_depth"),
                compilation_options: Default::default(),
                targets: &[],
            }),
            primitive: Default::default(),
            multisample: wgpu::MultisampleState {
                count: samples,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        for perspective in [false, true] {
            let mut camera = if perspective {
                Camera::default()
            } else {
                Camera::orthographic([0., 0., 5.], [0.; 3], [0., 1., 0.], 50.)
            };
            camera.near = 1.;
            camera.far = 5.;
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&fill);
                pass.draw(0..3, 0..2);
            }
            Pass::draw(&mut cache, &device, &mut encoder, &depth, &colour, camera);
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 256,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                dest.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(256),
                        rows_per_image: Some(1),
                    },
                },
                size,
            );
            queue.submit([encoder.finish()]);
            buf.slice(..).map_async(wgpu::MapMode::Read, |v| v.unwrap());
            device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(15)),
                })
                .unwrap();
            let pixels = buf.slice(..).get_mapped_range().unwrap();
            let mid = if perspective { 170 } else { 128 };
            eprintln!(
                "samples={samples} perspective={perspective} {:?}",
                &pixels[..16]
            );
            assert_eq!(
                &pixels[..16],
                &[
                    255, 255, 255, 255, mid, mid, mid, 255, 0, 0, 0, 255, 0, 0, 0, 255
                ]
            );
        }
    }
}
