// SPDX-License-Identifier: LGPL-2.1-or-later
//! Rasterize primary surfaces during navigation. Once still, trace soft
//! shadows on a bounded worker and relight the matching camera only.
use super::{Camera, RefinementKey, RenderState, TrackedPresentationSnapshot, wgpu};
use lamynus_render::optix;
use std::sync::{Arc, mpsc};

type Image = Result<Vec<u8>, String>;
type Task = Box<dyn FnOnce() + Send>;

pub(super) struct Lighting {
    key: RefinementKey,
    camera: Camera,
    snapshot: super::PresentationKey,
    active: Arc<()>,
    pending: Option<mpsc::Receiver<Image>>,
    pub texture: Option<wgpu::TextureView>,
    pub status: String,
}

impl Lighting {
    pub fn matches(
        &self,
        key: RefinementKey,
        camera: Camera,
        snapshot: &TrackedPresentationSnapshot,
    ) -> bool {
        self.key == key && self.camera == camera && self.snapshot == snapshot.key
    }

    pub fn start(
        key: RefinementKey,
        camera: Camera,
        snapshot: Arc<TrackedPresentationSnapshot>,
    ) -> Self {
        static WORKER: std::sync::OnceLock<Option<mpsc::SyncSender<Task>>> =
            std::sync::OnceLock::new();
        let mut result = Self {
            key,
            camera,
            snapshot: snapshot.key,
            active: Arc::new(()),
            pending: None,
            texture: None,
            status: "GPU preview · OptiX unavailable".into(),
        };
        if !optix::AVAILABLE {
            return result;
        }
        let Some(worker) = WORKER.get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<Task>(4);
            std::thread::Builder::new()
                .name("lamynus-optix".into())
                .spawn(move || {
                    while let Ok(task) = rx.recv() {
                        task();
                    }
                })
                .ok()
                .map(|_| tx)
        }) else {
            return result;
        };
        let (tx, rx) = mpsc::channel();
        let active = Arc::downgrade(&result.active);
        if worker
            .try_send(Box::new(move || {
                if active.strong_count() == 0 { return; }
                let image = trace(&snapshot, camera, key.size);
                let _ = tx.send(image);
            }))
            .is_ok()
        {
            result.pending = Some(rx);
            result.status = "GPU preview · tracing OptiX shadows…".into();
        } else {
            result.status = "GPU preview · OptiX busy".into();
        }
        result
    }

    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }

    /// True when the raster preview must be redrawn with a new light map.
    pub fn poll(&mut self, state: &RenderState) -> bool {
        let Some(rx) = &self.pending else {
            return false;
        };
        let image = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err("OptiX worker stopped".to_owned()),
            Ok(image) => image,
        };
        self.pending = None;
        match image {
            Err(msg) => {
                self.status = format!("GPU preview · {msg}");
                false
            }
            Ok(data) => {
                let (width, height) = self.key.size;
                let size = wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                };
                let texture = state.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("OptiX shadow visibility"),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::R8Unorm,
                    usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                state.queue.write_texture(
                    texture.as_image_copy(),
                    &data,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(width),
                        rows_per_image: None,
                    },
                    size,
                );
                self.texture = Some(texture.create_view(&Default::default()));
                self.status = "GPU · OptiX shadows".into();
                true
            }
        }
    }
}

fn trace(
    snapshot: &TrackedPresentationSnapshot,
    camera: Camera,
    (width, height): (u32, u32),
) -> Image {
    let mut world = Vec::new();
    for object in snapshot.scene.objects.iter().filter(|o| o.visible) {
        let lamynus_scene::scene::RenderBuffers::Mesh {
            vertices,
            triangles,
            ..
        } = object.buffers.as_ref()
        else {
            continue;
        };
        if triangles.len() > (optix::MAX_VERTICES - world.len()) / 3 {
            return Err("OptiX preview limit (2M triangles)".into());
        }
        world
            .try_reserve(triangles.len() * 3)
            .map_err(|_| "OptiX staging limit")?;
        for &(ids, face) in triangles {
            if object.hidden_faces.get(face as usize) == Some(&true) {
                continue;
            }
            for id in ids {
                let p = *vertices.get(id as usize).ok_or("invalid triangle")?;
                world.push(
                    object
                        .transform
                        .point(p)
                        .map_err(|_| "invalid transform")?
                        .map(|v| v as f32),
                );
            }
        }
    }
    if world.is_empty() {
        return Err("no surfaces".into());
    }
    optix::lighting(&world, camera, width, height)
}
