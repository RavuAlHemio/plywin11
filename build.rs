use std::path::PathBuf;

use bindgen;
use pkg_config;


fn main() {
    println!("cargo::rerun-if-changed=src/wrapper.h");

    let ply_splash_core = pkg_config::probe_library("ply-splash-core")
        .expect("failed to find ply_splash_core using pkg-config");
    let bindings = bindgen::Builder::default()
        .header("src/wrapper.h")
        .clang_args(
            ply_splash_core
                .include_paths
                .iter()
                .map(|path| format!("-I{}", path.display())),
        )
        .allowlist_item("ply_.+")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate().expect("failed to generate bindings");
    let out_path = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("failed to write bindings");
}
