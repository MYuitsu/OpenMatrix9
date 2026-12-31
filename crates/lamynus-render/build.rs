// SPDX-License-Identifier: LGPL-2.1-or-later
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(lamynus_optix)");
    for name in ["OPTIX_ROOT", "CUDA_PATH", "LOCALAPPDATA"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    println!("cargo:rerun-if-changed=../../native/optix");
    if env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-msvc") {
        return;
    }
    let Some(cuda) = env::var_os("CUDA_PATH").map(PathBuf::from) else {
        return;
    };
    let sdk = env::var_os("OPTIX_ROOT").map(PathBuf::from).or_else(|| {
        env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("LAMYNUS-SDKs/optix-dev-9.0.0"))
    });
    let Some(include) = sdk
        .map(|p| p.join("include"))
        .filter(|p| p.join("optix.h").exists())
    else {
        return;
    };
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .flag("/std:c++17")
        .flag("/EHsc")
        .include(&include)
        .include(cuda.join("include"))
        .file("../../native/optix/bridge.cpp");
    let compiler = build.get_compiler();
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("lighting.ptx");
    let result = Command::new(cuda.join("bin/nvcc.exe"))
        .envs(compiler.get_envs())
        .args(["--ptx", "--std=c++17", "-arch=compute_75", "-ccbin"])
        .arg(compiler.path())
        .arg("-I")
        .arg(&include)
        .arg("../../native/optix/lighting.cu")
        .arg("-o")
        .arg(output)
        .status()
        .expect("OptiX device compiler");
    assert!(result.success(), "OptiX device compilation failed");
    build.compile("lamynus_optix");
    println!("cargo:rustc-link-lib=cfgmgr32");
    println!("cargo:rustc-link-lib=advapi32");
    println!("cargo:rustc-cfg=lamynus_optix");
}
