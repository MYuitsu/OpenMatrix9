use lamynus_render::{MeshData, scene::SceneBatch};

#[test]
fn sculpt_range_writes_positions_and_normals_without_touching_other_meshes_or_indices() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let read = |source: &wgpu::Buffer, size: u64| {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(source, 0, &buf, 0, size);
        queue.submit([encoder.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = slice.get_mapped_range().unwrap().to_vec();
        buf.unmap();
        bytes
    };
    let mut triangle = MeshData::new(
        vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        vec![0, 1, 2],
    );
    triangle.normals = vec![[0., 0., 1.]; 3];
    let model = std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1. } else { 0. }));
    let mut b = SceneBatch::new(device.clone(), queue.clone());
    let ordinary = b.add_mesh(&triangle, model, [1.; 4]);
    let sculpt = b.add_sculpt_mesh(&triangle, model, [1.; 4]);
    b.flush_uploads();
    let handles = b.geometry_buffer_handles();
    assert_eq!(handles.len(), 4);
    let before = read(&handles[0], 72);
    let original_indices = read(&handles[3], 12);
    let record = [1., 2., 3., 0., 1., 0.];
    b.update_sculpt_surface(ordinary, &[(1, record)]);
    b.update_sculpt_surface(sculpt, &[(3, record), (0, record)]);
    b.update_sculpt_surface(sculpt, &[(1, record)]);
    let after = read(&handles[2], 72);
    assert_eq!(&before[..24], &after[..24]);
    assert_eq!(&after[24..48], &record.map(f32::to_le_bytes).concat());
    assert_eq!(&before[48..], &after[48..]);
    assert_eq!(read(&handles[3], 12), original_indices);
    triangle.positions.push([1., 1., 0.]);
    triangle.normals.push([0., 0., 1.]);
    triangle.indices.extend([1, 3, 2]);
    assert!(!b.replace_sculpt_mesh(ordinary, &triangle));
    assert!(b.replace_sculpt_mesh(sculpt, &triangle));
    assert_eq!(b.geometry_buffer_handles(), handles);
    assert_eq!(
        read(&handles[3], 24),
        triangle
            .indices
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>()
    );
    assert_eq!(read(&handles[0], 72), before);
}
