// SPDX-License-Identifier: LGPL-2.1-or-later
//! GPU shadow visibility for the settled viewport, in top-down pixel order.
use crate::{Camera, Projection, cross, normalize, sub};

pub const AVAILABLE: bool = cfg!(lamynus_optix);
pub const MAX_VERTICES: usize = 6_000_000;
pub const MAX_PIXELS: usize = 16_777_216;

#[cfg(lamynus_optix)]
unsafe extern "C" {
    fn lamynus_optix_light(
        ptx: *const u8,
        bytes: usize,
        vertices: *const [f32; 3],
        count: u32,
        camera: *const [f32; 15],
        width: u32,
        height: u32,
        output: *mut u8,
    ) -> i32;
}

pub fn lighting(
    vertices: &[[f32; 3]],
    camera: Camera,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or("image overflow")?;
    if width < 2
        || height == 0
        || pixels > MAX_PIXELS
        || vertices.is_empty()
        || vertices.len() > MAX_VERTICES
        || vertices.len() % 3 != 0
        || vertices.iter().flatten().any(|x| !x.is_finite())
    {
        return Err("invalid or oversized scene".into());
    }
    let f = normalize(sub(camera.target, camera.eye));
    let r = normalize(cross(f, camera.up));
    let u = cross(r, f);
    let (span, ortho) = match camera.projection {
        Projection::Perspective { vertical_fov_rad } => ((vertical_fov_rad * 0.5).tan(), 0.),
        Projection::Orthographic { vertical_span } => (vertical_span * 0.5, 1.),
    };
    let mut params = [0.; 15];
    params[..3].copy_from_slice(&camera.eye);
    params[3..6].copy_from_slice(&f);
    params[6..9].copy_from_slice(&r.map(|v| v * span * width as f32 / height as f32));
    params[9..12].copy_from_slice(&u.map(|v| v * span));
    params[12..].copy_from_slice(&[camera.near, camera.far, ortho]);
    if !params.iter().all(|x| x.is_finite()) || camera.near < 0. || camera.far <= camera.near {
        return Err("invalid camera".into());
    }
    #[cfg(lamynus_optix)]
    {
        const PTX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lighting.ptx"));
        static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = SERIAL.lock().map_err(|_| "OptiX unavailable")?;
        let mut output = vec![0; pixels];
        // SAFETY: validated contiguous triples, exact output extent, matching
        // repr of 15 floats. The synchronous bridge retains no caller buffers.
        let rc = unsafe {
            lamynus_optix_light(
                PTX.as_ptr(),
                PTX.len(),
                vertices.as_ptr(),
                vertices.len() as u32,
                &params,
                width,
                height,
                output.as_mut_ptr(),
            )
        };
        if rc != 0 {
            return Err(format!("CUDA / OptiX error {rc}"));
        }
        Ok(output)
    }
    #[cfg(not(lamynus_optix))]
    Err("OptiX SDK unavailable at build time".into())
}

#[cfg(all(test, lamynus_optix))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs NVIDIA GPU and driver"]
    fn shadow_moves_with_blocker() {
        let mut triangles = vec![[-10., -10., 0.], [10., -10., 0.], [0., 10., 0.]];
        let camera = Camera {
            eye: [0., 0., 10.],
            target: [0.; 3],
            up: [0., 1., 0.],
            projection: Projection::Orthographic { vertical_span: 8. },
            near: 0.1,
            far: 20.,
        };
        let a = lighting(&triangles, camera, 128, 128).unwrap();
        assert!(a.iter().all(|v| *v == 255));
        triangles.extend([[-1., -1., 2.], [1., -1., 2.], [0., 1., 2.]]);
        let b = lighting(&triangles, camera, 128, 128).unwrap();
        let shadow = b.iter().filter(|&&v| v < 240).count();
        eprintln!("OptiX shadow coverage {shadow}");
        assert!(shadow > 100 && shadow < 3000);
    }
}
