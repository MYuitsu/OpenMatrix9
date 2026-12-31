// SPDX-License-Identifier: LGPL-2.1-or-later
//! Object-on-curve UI overlay, separate from asynchronously published scenes.
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use eframe::{egui, egui_wgpu, wgpu};
use crate::session::{Controller, gem_curve_gpu::{ObjectCurveGpuBatches, ObjectCurveWireKey, object_curve_wire_key, object_curve_wire_snapshot}};
use lamynus_render::instanced_wire::InstancedWireView;

struct Current {
    data: Arc<ObjectCurveGpuBatches>,
    valid: Arc<AtomicBool>,
}

struct Frame {
    data: Arc<ObjectCurveGpuBatches>,
    view: InstancedWireView,
    valid: Arc<AtomicBool>,
}

struct Pending {
    frame: u64,
    data: Arc<Frame>,
    done: Option<Arc<AtomicBool>>,
}

#[derive(Default)]
pub(super) struct ObjectPreviewGpu {
    current: Option<Current>,
    pending: Vec<Pending>,
}

struct Paint(Arc<Frame>);
impl egui_wgpu::CallbackTrait for Paint {
    fn paint(&self, _: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, _: &egui_wgpu::CallbackResources) {
        if self.0.valid.load(Ordering::Acquire) {
            for batch in &self.0.data.batches { batch.paint(pass, &self.0.view); }
        }
    }
}

impl ObjectPreviewGpu {
    /// Called on the following UI frame, after egui submitted the prior one.
    pub fn begin_frame(&mut self, frame: u64, queue: &wgpu::Queue) {
        for pending in &mut self.pending {
            if pending.frame < frame && pending.done.is_none() {
                let done = Arc::new(AtomicBool::new(false));
                let signal = done.clone();
                queue.on_submitted_work_done(move || signal.store(true, Ordering::Release));
                pending.done = Some(done);
            }
        }
        self.pending.retain(|item| !item.done.as_ref().is_some_and(|done| done.load(Ordering::Acquire)));
    }

    pub fn invalidate_unless(&mut self, expected: Option<ObjectCurveWireKey>) {
        if self.current.as_ref().is_some_and(|current| Some(current.data.key) != expected) {
            if let Some(current) = self.current.take() { current.valid.store(false, Ordering::Release); }
        }
    }

    /// Includes current, encoded and submitted buffers once each.
    pub fn known_bytes(&self) -> Option<u64> {
        let mut buffers: Vec<wgpu::Buffer> = Vec::new();
        let mut add = |buffer: &wgpu::Buffer| {
            if !buffers.contains(buffer) { buffers.push(buffer.clone()); }
        };
        if let Some(current) = &self.current {
            for batch in &current.data.batches { for buffer in batch.buffers() { add(buffer); } }
        }
        for pending in &self.pending {
            for batch in &pending.data.data.batches { for buffer in batch.buffers() { add(buffer); } }
            add(pending.data.view.buffer());
        }
        buffers.iter().try_fold(0u64, |total, buffer| total.checked_add(buffer.size()))
    }

    /// The caller supplies a fresh aggregate inventory and selected-adapter
    /// headroom; failures leave the existing CPU preview active.
    pub fn paint(&mut self, ui: &egui::Ui, rect: egui::Rect, camera: lamynus_render::Camera,
        controller: &Controller, state: &egui_wgpu::RenderState, frame: u64, other_bytes: Option<u64>) -> bool {
        let expected = object_curve_wire_key(controller).ok().flatten();
        self.invalidate_unless(expected);
        if expected.is_none() { return false; }
        let Some(other_bytes) = other_bytes else { return false };
        let budget = crate::gpu_budget::selected_adapter_preview(&state.adapter, &state.device);
        // Shared or unknown GPU memory also needs retained system-RAM admission.
        if budget.ram_accounting_required != Some(false) { return false; }
        let Some(known) = self.known_bytes().and_then(|own| own.checked_add(other_bytes)) else { return false };
        let available = budget.configured_ceiling_bytes.saturating_sub(known)
            .min(budget.os_remaining_after_headroom_bytes.unwrap_or(u64::MAX));
        let new_revision = self.current.is_none();
        if new_revision {
            let Ok(Some(snapshot)) = object_curve_wire_snapshot(controller) else { return false };
            // Bound draw work as well as storage: a small shared mesh instanced
            // many times can otherwise submit an excessive number of vertices.
            let work = snapshot.groups.iter().try_fold(0u64, |total, group| {
                total.checked_add((group.points.len() as u64).checked_mul(group.models.len() as u64)?)
            });
            if work.is_none_or(|vertices| vertices > 16_000_000) { return false; }
            // Reserve a view uniform in addition to the geometry allocation.
            let Some(geometry_allowance) = available.checked_sub(80) else { return false };
            let Ok(data) = ObjectCurveGpuBatches::upload(controller, state.device.clone(), state.target_format,
                snapshot, geometry_allowance) else { return false };
            self.current = Some(Current { data: Arc::new(data), valid: Arc::new(AtomicBool::new(true)) });
        } else if available < 80 { return false; }
        let Some(current) = self.current.as_ref() else { return false };
        let Some(batch) = current.data.batches.first() else { return false };
        let scale = ui.ctx().pixels_per_point();
        let width = (rect.width() * scale).round().max(0.) as u32;
        let height = (rect.height() * scale).round().max(0.) as u32;
        if self.pending.try_reserve(1).is_err() { return false; }
        let color = if state.target_format.is_srgb() { [0.156, 0.831, 0.402, 1.] }
            else { [110. / 255., 235. / 255., 170. / 255., 1.] };
        let Some(view) = batch.prepare_view(camera, width, height, color) else { return false };
        let resource = Arc::new(Frame { data: current.data.clone(), view, valid: current.valid.clone() });
        self.pending.push(Pending { frame, data: resource.clone(), done: None });
        ui.painter().with_clip_rect(rect).add(egui_wgpu::Callback::new_paint_callback(rect, Paint(resource)));
        if new_revision && std::env::var_os("LAMYNUS_OBJECT_PREVIEW_TRACE").is_some() {
            eprintln!("LAMYNUS_OBJECT_PREVIEW_GPU queued bytes={} groups={}", current.data.gpu_bytes, current.data.batches.len());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::InvocationOrigin;
    use lamynus_core::{budget::Limits, geometry::{Curve, Geometry}, model::{Document, Entity}};

    fn callback_has_pixels(state: &egui_wgpu::RenderState, frame: Arc<Frame>, rect: egui::Rect) -> bool {
        let device = &state.device;
        let texture = device.create_texture(&wgpu::TextureDescriptor { label: Some("preview callback test"),
            size: wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 }, mip_level_count: 1,
            sample_count: 1, dimension: wgpu::TextureDimension::D2, format: state.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        let target = texture.create_view(&Default::default());
        let readback = device.create_buffer(&wgpu::BufferDescriptor { label: Some("preview callback pixels"), size: 128 * 128 * 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &target, depth_slice: None, resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None }).forget_lifetime();
            let info = egui::PaintCallbackInfo { viewport: rect, clip_rect: rect, pixels_per_point: 1., screen_size_px: [128, 128] };
            egui_wgpu::CallbackTrait::paint(&Paint(frame), info, &mut pass, &Default::default());
        }
        encoder.copy_texture_to_buffer(wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0,
            origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, wgpu::TexelCopyBufferInfo {
            buffer: &readback, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(512), rows_per_image: Some(128) } },
            wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 });
        state.queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        let pixels = slice.get_mapped_range().unwrap();
        let found = pixels.chunks_exact(4).any(|pixel| pixel[1] > 100);
        drop(pixels); readback.unmap();
        found
    }

    #[test]
    fn viewport_callback_tracks_frames_and_invalidates_old_preview() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN, flags: Default::default(), memory_budget_thresholds: Default::default(),
            backend_options: Default::default(), display: Default::default(),
        });
        let state = pollster::block_on(egui_wgpu::RenderState::create(
            &egui_wgpu::WgpuConfiguration::default(), &instance, None, Default::default())).expect("GPU render state");
        if crate::gpu_budget::selected_adapter_preview(&state.adapter, &state.device).ram_accounting_required != Some(false) {
            eprintln!("SKIP: adapter does not expose dedicated-memory accounting"); return;
        }
        let line = |name, start, end| Entity::new(name, Geometry::Curve(Curve::Line { start, end, domain: [0., 1.] }), None);
        let row = line("row", [-3., 0., 0.], [3., 0., 0.]);
        let source = line("source", [-0.4, -0.2, 0.], [0.4, 0.2, 0.]);
        let ids = [row.id, source.id];
        let mut document = Document::with_template_tolerance("GPU callback");
        document.entities.insert(row.id, row);
        document.entities.insert(source.id, source);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&[ids[0]]).unwrap();
        controller.dispatch(crate::session::gem_placement::ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[ids[1]]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        let mut cache = ObjectPreviewGpu::default();
        let context = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(128., 128.));
        let camera = lamynus_render::Camera::orthographic([0., 0., 10.], [0.; 3], [0., 1., 0.], 8.);
        let mut painted = false;
        let mut output = context.run_ui(Default::default(), |ui| {
            assert!(!cache.paint(ui, rect, camera, &controller, &state, 1, None));
            painted = cache.paint(ui, rect, camera, &controller, &state, 1, Some(0));
        });
        assert!(painted);
        assert!(output.shapes.iter().any(|shape| matches!(shape.shape, egui::Shape::Callback(_))));
        output.textures_delta.clear();
        assert_eq!(cache.pending.len(), 1);
        let bytes = cache.known_bytes().unwrap();
        assert!(bytes > 80);
        assert!(callback_has_pixels(&state, cache.pending[0].data.clone(), rect));
        let previous = cache.current.as_ref().unwrap().valid.clone();
        controller.submit("Size=6").unwrap();
        cache.invalidate_unless(object_curve_wire_key(&controller).unwrap());
        assert!(!previous.load(Ordering::Acquire));
        assert!(!callback_has_pixels(&state, cache.pending[0].data.clone(), rect));
        assert_eq!(cache.known_bytes(), Some(bytes), "encoded frame stays accounted");
        cache.begin_frame(1, &state.queue);
        assert_eq!(cache.pending.len(), 1, "same-frame work has not been submitted yet");
        state.queue.submit([]);
        cache.begin_frame(2, &state.queue);
        state.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        cache.begin_frame(3, &state.queue);
        assert!(cache.pending.is_empty());
        assert_eq!(cache.known_bytes(), Some(0));
    }
}
