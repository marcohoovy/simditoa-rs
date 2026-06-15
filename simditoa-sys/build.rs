use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rustc-link-lib=simditoa");

    cc::Build::new()
        .cpp(true) // enable C++ mode
        .std("c++17")
        .file("simditoa/src/simditoa.cpp")
        .include("simditoa/include")
        .flag_if_supported("-mavx512ifma")
        .flag_if_supported("-mavx512vbmi")
        .flag_if_supported("-mavx512dq")
        .flag_if_supported("-mavx512vl")
        .flag_if_supported("-mavx512bw")
        .flag_if_supported("-mavx512f")
        .compile("simditoa");

    println!("cargo:rerun-if-changed=wrapper.h");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg("-Isimditoa/include")
        .clang_arg("-xc++")
        .clang_arg("-std=c++17")
        .enable_cxx_namespaces()
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .use_core()
        .generate()
        .expect("Unable to generate bindings");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).unwrap();
}
