//! Build the OCCT C ABI bridge.
//!
//! The pin lives in `native/occt/pin.json`; `implementation/tools/fetch_occt.py` materialises the SDK
//! from the official 8.0.1 release. Override the two directories with `OCCT_INCLUDE_DIR` and
//! `OCCT_LIB_DIR` when the SDK sits elsewhere.
//!
//! MSVC is required: OCCT's release is built with the vc14 toolset and converts access violations into
//! C++ exceptions only when the caller is compiled with `/EHa`, which is what [the bridge] relies on to
//! keep a kernel fault from taking the process down.
use std::env;
use std::path::PathBuf;

fn main() {
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let macos = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos");
    let linux = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux");
    assert!(msvc || macos || linux, "OCCT SDK setup supports Windows MSVC, macOS and Linux");
    let sdk = PathBuf::from(env::var("LAMYNUS_OCCT_SDK").unwrap_or_else(|_| {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../build/standalone-deps/occt-8.0.1-sdk"
        )
        .into()
    }));
    let include = env::var("OCCT_INCLUDE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| sdk.join("include/opencascade"));
    let library = env::var("OCCT_LIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| sdk.join("lib"));
    assert!(
        include.join("Standard_Version.hxx").exists(),
        "OCCT headers missing at {}; run implementation/tools/fetch_occt.py",
        include.display()
    );
    assert!(
        library.join(if macos { "libTKernel.dylib" } else if linux { "libTKernel.so" } else { "TKernel.lib" }).exists(),
        "OCCT import libraries missing at {}",
        library.display()
    );

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++20")
        .include(&include)
        .file("src/bridge.cpp")
        .file("src/brep_bridge.cpp")
        .file("src/creation_bridge.cpp")
        .file("src/extrusion_bridge.cpp")
        .file("src/editing_bridge.cpp")
        .file("src/transform_bridge.cpp")
        .file("src/intersect_bridge.cpp")
        .file("src/measurement_bridge.cpp")
        .file("src/face_nurbs_bridge.cpp")
        // OCCT hides M_PI under strict C++17 and its headers use std::min/std::max.
        .define("_USE_MATH_DEFINES", None)
        .define("NOMINMAX", None)
        .define("WIN32_LEAN_AND_MEAN", None)
        .warnings(false);
    let brep_3dm = env::var_os("CARGO_FEATURE_3DM_BREP").is_some();
    let mut opennurbs_library = PathBuf::new();
    let mut opennurbs_zlib = PathBuf::new();
    if brep_3dm {
        let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
        let root = manifest
            .parent()
            .and_then(|path| path.parent())
            .expect("workspace root");
        let opennurbs_include = env::var("LAMYNUS_OPENNURBS_INCLUDE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| root.join("build/standalone-deps/opennurbs"));
        opennurbs_library = env::var("LAMYNUS_OPENNURBS_LIB")
            .map(PathBuf::from)
            .unwrap_or_else(|_| root.join("build/native-brep/out/opennurbs/Release"));
        opennurbs_zlib = env::var("LAMYNUS_OPENNURBS_ZLIB")
            .map(PathBuf::from)
            .unwrap_or_else(|_| opennurbs_library.join("../zlib/Release"));
        assert!(
            opennurbs_library.join(if msvc { "opennurbsStatic.lib" } else { "libopennurbsStatic.a" }).exists(),
            "openNURBS static archive not found at {}; build build/native-brep first or set LAMYNUS_OPENNURBS_LIB",
            opennurbs_library.display()
        );
        assert!(
            opennurbs_zlib.join(if msvc { "zlib.lib" } else { "libzlib.a" }).exists(),
            "zlib.lib not found at {}; set LAMYNUS_OPENNURBS_ZLIB",
            opennurbs_zlib.display()
        );
        let legacy = manifest.join("src/legacy3dm");
        for file in [
            "ThreeDmBrep.cpp",
            "ThreeDmSurfaces.cpp",
            "ThreeDmSolidShells.cpp",
            "legacy_validation.cpp",
            "brep_curve_adapter.cpp",
            "brep_3dm_bridge.cpp",
        ] {
            build.file(legacy.join(file));
        }
        build
            .include(&opennurbs_include)
            .include(&legacy)
            .define("ON_CMAKE_BUILD", None);
        println!("cargo:rerun-if-changed={}", legacy.display());
        println!("cargo:rerun-if-changed={}", opennurbs_include.join("opennurbs_version.h").display());
        println!("cargo:rerun-if-env-changed=LAMYNUS_OPENNURBS_INCLUDE");
        println!("cargo:rerun-if-env-changed=LAMYNUS_OPENNURBS_LIB");
        println!("cargo:rerun-if-env-changed=LAMYNUS_OPENNURBS_ZLIB");
    }
    if msvc {
        build.flag("/EHa");
    }
    build.compile("lamynus_occt_bridge");

    println!("cargo:rustc-link-search=native={}", library.display());
    // Modeling, topology, mesh and boolean toolkits the bridge exercises.
    for toolkit in [
        "TKernel",
        "TKMath",
        "TKG2d",
        "TKG3d",
        "TKGeomBase",
        "TKBRep",
        "TKTopAlgo",
        "TKGeomAlgo",
        "TKPrim",
        "TKBO",
        "TKBool",
        "TKMesh",
        "TKFillet",
        "TKOffset",
        "TKShHealing",
    ] {
        println!("cargo:rustc-link-lib=dylib={toolkit}");
    }
    if brep_3dm {
        println!("cargo:rustc-link-lib=dylib=TKShHealing");
        println!(
            "cargo:rustc-link-search=native={}",
            opennurbs_library.display()
        );
        println!(
            "cargo:rustc-link-search=native={}",
            opennurbs_zlib.display()
        );
        if linux {
            // Load the bundled zlib before openNURBS so GNU ld sees its allocator
            // references when it scans the openNURBS archive.
            println!("cargo:rustc-link-lib=static:+whole-archive=zlib");
            println!("cargo:rustc-link-lib=static=opennurbsStatic");
            let uuid = opennurbs_library.join("android_uuid");
            println!("cargo:rustc-link-search=native={}", uuid.display());
            println!("cargo:rustc-link-lib=static=android_uuid");
        } else {
            println!("cargo:rustc-link-lib=static=opennurbsStatic");
            println!("cargo:rustc-link-lib=static=zlib");
        }
        if !msvc {
            // Cargo links the static SDK directly and does not inherit the
            // pinned openNURBS CMake target's private FreeType dependency.
            let freetype = opennurbs_library.join("freetype263");
            println!("cargo:rustc-link-search=native={}", freetype.display());
            println!("cargo:rustc-link-lib=static=opennurbs_public_freetype");
        }
        if msvc {
            for library in ["Shlwapi", "Usp10", "shell32", "advapi32", "Gdi32", "User32"] {
                println!("cargo:rustc-link-lib=dylib={library}");
            }
        } else if macos {
            for framework in ["CoreGraphics", "CoreText", "Foundation"] {
                println!("cargo:rustc-link-lib=framework={framework}");
            }
        }
    }
    // GetProcessMemoryInfo, used by the lifetime probe.
    if msvc {
        println!("cargo:rustc-link-lib=dylib=psapi");
    }
    println!("cargo:rerun-if-env-changed=LAMYNUS_OCCT_SDK");
    println!("cargo:rerun-if-env-changed=OCCT_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=OCCT_LIB_DIR");
    println!("cargo:rerun-if-changed=src/bridge.cpp");
    println!("cargo:rerun-if-changed=src/face_nurbs_bridge.cpp");
    println!("cargo:rerun-if-changed=src/brep_bridge.cpp");
    println!("cargo:rerun-if-changed=src/brep_snapshot.hxx");
    println!("cargo:rerun-if-changed=src/axis_box_certificate.hxx");
    println!("cargo:rerun-if-changed=src/creation_bridge.cpp");
    println!("cargo:rerun-if-changed=src/extrusion_bridge.cpp");
    println!("cargo:rerun-if-changed=src/editing_bridge.cpp");
    println!("cargo:rerun-if-changed=src/transform_bridge.cpp");
    println!("cargo:rerun-if-changed=src/intersect_bridge.cpp");
    println!("cargo:rerun-if-changed=src/measurement_bridge.cpp");
}
