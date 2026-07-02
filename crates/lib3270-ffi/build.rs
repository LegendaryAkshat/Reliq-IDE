use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    // Set LIBCLANG_PATH so bindgen can find libclang.dll in MSYS2 mingw64/bin
    if env::var("LIBCLANG_PATH").is_err() {
        unsafe {
            env::set_var("LIBCLANG_PATH", r"C:\msys64\mingw64\bin");
        }
    }

    // Prepend mingw64/bin to PATH so LoadLibraryExW can resolve dependencies for libclang.dll
    if let Ok(path) = env::var("PATH") {
        let new_path = format!(r"C:\msys64\mingw64\bin;{}", path);
        unsafe {
            env::set_var("PATH", new_path);
        }
    }

    // Allow overriding via environment variable
    let include_path = env::var("LIB3270_INCLUDE_DIR")
        .unwrap_or_else(|_| r"include".to_string());

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Generate bindings
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{}", include_path))
        .clang_arg("-D_WIN32")
        // We only generate types, constants, and variables to avoid linking extern functions directly
        .ignore_functions()
        .layout_tests(false)
        .generate()
        .expect("Unable to generate bindings");

    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}

