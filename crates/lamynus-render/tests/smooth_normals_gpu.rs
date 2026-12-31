use lamynus_render::{Camera, Projection, normals, scene::SceneBatch, shapes};

#[test]
fn live_batch_interpolates_normals_and_retains_the_same_silhouette() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .expect("GPU adapter required for this validation");
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .unwrap();
    let colour = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("normals proof"),
        size: wgpu::Extent3d {
            width: 256,
            height: 256,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("normals depth"),
        size: colour.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let sphere = shapes::sphere(12, 16, 1.);
    let faces: Vec<_> = sphere
        .indices
        .chunks_exact(3)
        .map(|t| ([t[0], t[1], t[2]], 0))
        .collect();
    let smooth = normals::smooth_faces(sphere.positions.clone(), &faces);
    let model = [
        [1., 0., 0., 0.],
        [0., 1., 0., 0.],
        [0., 0., 1., 0.],
        [0., 0., 0., 1.],
    ];
    let camera = Camera {
        eye: [0., -4., 1.],
        target: [0.; 3],
        up: [0., 0., 1.],
        projection: Projection::Perspective {
            vertical_fov_rad: 0.7,
        },
        near: 0.1,
        far: 100.,
    };
    let mut results = Vec::new();
    let mut masked = smooth.clone();
    for (n, p) in masked.normals.iter_mut().zip(&masked.positions) {
        if p[0] < 0. {
            *n = lamynus_render::scene::sculpt_mask_normal(*n, 255);
        }
    }
    let mut groups = masked.clone();
    for n in &mut groups.normals {
        *n = lamynus_render::scene::face_set_normal(*n, 1);
    }
    for (label, mesh) in [
        ("flat", sphere),
        ("smooth", smooth),
        ("mask", masked.clone()),
        ("ordinary", masked),
        ("groups", groups),
    ] {
        let mut batch = SceneBatch::new(device.clone(), queue.clone());
        if matches!(label, "mask" | "groups") {
            batch.add_sculpt_mesh(&mesh, model, [0.8, 0.8, 0.8, 1.]);
        } else {
            batch.add_mesh(&mesh, model, [0.8, 0.8, 0.8, 1.]);
        }
        batch
            .render_into(
                &colour.create_view(&Default::default()),
                &depth.create_view(&Default::default()),
                camera,
                256,
                256,
            )
            .unwrap();
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("normals pixels"),
            size: 256 * 256 * 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &colour,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(1024),
                    rows_per_image: Some(256),
                },
            },
            colour.size(),
        );
        queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .unwrap();
        let data = slice.get_mapped_range().unwrap();
        let pixels = data.to_vec();
        drop(data);
        buffer.unmap();
        if let Some(directory) = std::env::var_os("LAMYNUS_NORMALS_PROOF_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            let mut ppm = b"P6\n256 256\n255\n".to_vec();
            ppm.extend(pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]));
            std::fs::write(directory.join(format!("{label}.ppm")), ppm).unwrap();
        }
        results.push(pixels);
    }
    let painted = |bytes: &Vec<u8>| bytes.chunks_exact(4).map(|p| p[0] > 30).collect::<Vec<_>>();
    let pixel = |frame: usize, x: usize| results[frame][(128 * 256 + x) * 4];
    assert!(pixel(1, 80) > 40 && pixel(2, 80) < 15);
    assert_eq!(pixel(1, 176), pixel(2, 176));
    assert_eq!(
        pixel(2, 80),
        pixel(4, 80),
        "a full mask covers the group tint"
    );
    let right = (128 * 256 + 176) * 4;
    assert!(
        results[4][right] > results[4][right + 2] + 20,
        "first group is warm"
    );
    assert_eq!(results[4][right + 3], results[1][right + 3]);
    assert_eq!(
        pixel(1, 80),
        pixel(3, 80),
        "ordinary meshes must ignore normal length"
    );
    for (base, masked) in results[1].chunks_exact(4).zip(results[2].chunks_exact(4)) {
        assert_eq!(base[3], masked[3]);
    }
    assert_eq!(
        painted(&results[0]),
        painted(&results[1]),
        "shading cannot alter the silhouette"
    );
    let distinct = |pixels: &Vec<u8>| {
        pixels
            .chunks_exact(4)
            .filter(|p| p[0] > 30)
            .map(|p| p[0])
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    assert!(
        distinct(&results[1]) > distinct(&results[0]) + 30,
        "interpolation should remove flat triangle bands"
    );
    assert!(
        results[0]
            .iter()
            .zip(&results[1])
            .filter(|(a, b)| a != b)
            .count()
            > 3000
    );
}
