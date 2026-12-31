//! Dumps the TSClay Signet Ring and Ring (smooth, 3 steps) as OBJ for a look:
//! LAMYNUS_DUMP_DIR=<dir> cargo test -p lamynus-addon-subd --test signet_dump -- --nocapture
use lamynus_addon_geom::subd::sharp::{self, Sharpness};
use lamynus_subd::clay_rings::{Signet, signet_cage, signet_sharpness};

fn obj(p: &lamynus_addon_geom::subd::Poly) -> String {
    let mut s = String::new();
    for v in &p.verts {
        s += &format!("v {} {} {}\n", v[0], v[1], v[2]);
    }
    for f in &p.faces {
        s += "f";
        for i in f {
            s += &format!(" {}", i + 1);
        }
        s += "\n";
    }
    s
}

#[test]
fn dump_signet() {
    let g = Signet {
        r: 8.5, seal_width: 15.0, seal_depth: 15.0, corner_width: 2.25, corner_depth: 2.266,
        top_width: 15.0, top_thickness: 1.0, shoulder_width: 8.0, shoulder_thickness: 3.0,
        middle_width: 4.0, middle_thickness: 2.0, bottom_width: 4.0, bottom_thickness: 2.0,
    };
    let cage = signet_cage(&g);
    let s = signet_sharpness(&cage);
    let smooth = sharp::subdivide(&cage, 3, &s);
    assert!(!smooth.faces.is_empty());
    if let Ok(dir) = std::env::var("LAMYNUS_DUMP_DIR") {
        std::fs::write(format!("{dir}/signet_cage.obj"), obj(&cage)).unwrap();
        std::fs::write(format!("{dir}/signet_smooth.obj"), obj(&smooth)).unwrap();
        let plain = sharp::subdivide(&cage, 3, &Sharpness::default());
        std::fs::write(format!("{dir}/signet_plain.obj"), obj(&plain)).unwrap();
    }
}
