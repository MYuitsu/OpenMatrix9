use lamynus_render::{Camera, instanced_wire::InstancedWireBatch};

fn render_fixture(samples: u32, ui_mode: bool) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(), flags: Default::default(), memory_budget_thresholds: Default::default(),
        backend_options: Default::default(), display: Default::default(),
    });
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false,
        compatible_surface: None, apply_limit_buckets: false,
    })) else { eprintln!("SKIP: no GPU adapter"); return };
    eprintln!("adapter: {:?}", adapter.get_info());
    let format = if ui_mode { wgpu::TextureFormat::Bgra8Unorm } else { wgpu::TextureFormat::Rgba8Unorm };
    if samples == 4 && !adapter.get_texture_format_features(format).flags
        .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4) { eprintln!("SKIP: no 4x MSAA"); return; }
    let Ok((device, queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("instanced wire test"), required_features: wgpu::Features::empty(), required_limits: adapter.limits(),
        memory_hints: Default::default(), experimental_features: Default::default(), trace: wgpu::Trace::Off,
    })) else { panic!("GPU adapter could not create a device") };
    let mut batch = if ui_mode { InstancedWireBatch::for_ui(device.clone(), samples, format) }
        else { InstancedWireBatch::new(device.clone(), samples) };
    let points = [[-0.5, 0., 0.], [0.5, 0., 0.]];
    let transform = |x| [[1.,0.,0.,x],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
    let rotated = [[0.,-1.,0.,2.],[1.,0.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
    batch.set(&points, &[transform(-2.), rotated]).unwrap();
    assert_eq!(batch.counts(), (2, 2));
    assert_eq!(batch.gpu_buffer_bytes(), 24 + 2 * 64);
    assert!(batch.set(&[[f32::NAN, 0., 0.], [0.; 3]], &[transform(0.)]).is_err());
    assert_eq!(batch.counts(), (2, 2), "invalid update must keep the old batch");
    let other = if ui_mode {
        let mut other = batch.fork_empty();
        other.set(&points, &[[[1.,0.,0.,0.],[0.,1.,0.,2.],[0.,0.,1.,0.],[0.,0.,0.,1.]]]).unwrap();
        Some(other)
    } else { None };
    let texture = |format, usage, sample_count| device.create_texture(&wgpu::TextureDescriptor {
        label: Some("instanced wire output"), size: wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[],
    });
    let colour = texture(format, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, samples);
    let resolve = (samples > 1).then(|| texture(format, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, 1));
    let resolve_view = resolve.as_ref().map(|texture| texture.create_view(&Default::default()));
    let depth = texture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::RENDER_ATTACHMENT, samples);
    let colour_view = colour.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &colour_view,
                depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
        });
    }
    let camera = Camera::orthographic([0.,0.,10.], [0.;3], [0.,1.,0.], 8.);
    let _uniform = if ui_mode {
        let view = batch.prepare_view(camera, 64, 64, [0., 1., 0., 1.]).unwrap();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("UI paint pass"), color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &colour_view, depth_slice: None, resolve_target: resolve_view.as_ref(),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
            });
            assert!(batch.paint(&mut pass, &view));
            assert!(other.as_ref().unwrap().paint(&mut pass, &view));
        }
        view.buffer().clone()
    } else { batch.encode(&mut encoder, &colour_view, resolve_view.as_ref(), &depth_view, camera, 64, 64, [0., 1., 0., 1.]).unwrap() };
    let readback = device.create_buffer(&wgpu::BufferDescriptor { label: Some("wire readback"), size: 64 * 64 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(wgpu::TexelCopyTextureInfo { texture: resolve.as_ref().unwrap_or(&colour), mip_level: 0, origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All }, wgpu::TexelCopyBufferInfo { buffer: &readback,
        layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: Some(64) } },
        wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 });
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let pixels = slice.get_mapped_range().unwrap();
    let lit = |x0: usize, x1: usize| (29..=34).flat_map(|y| (x0..=x1).map(move |x| (y * 64 + x) * 4 + 1))
        .any(|index| pixels[index] > 100);
    assert!(lit(11, 21) && lit(43, 53), "both translated instances must render");
    assert!(!lit(27, 37), "the source must not also render at the origin");
    let vertical_end = (27..=29).any(|y| (46..=49).any(|x| pixels[(y * 64 + x) * 4 + 1] > 100));
    assert!(vertical_end, "the second instance must also rotate");
    if ui_mode { assert!((14..=17).any(|y| (28..=36).any(|x| pixels[(y * 64 + x) * 4 + 1] > 100)),
        "a second source group must share the view binding"); }
    drop(pixels); readback.unmap();
    batch.set(&[], &[]).unwrap();
    assert_eq!(batch.counts(), (0, 0));
}

#[test]
fn instanced_wires_render_separate_transforms_and_keep_valid_batch() {
    for ui_mode in [false, true] {
        render_fixture(1, ui_mode);
        render_fixture(4, ui_mode);
    }
}
