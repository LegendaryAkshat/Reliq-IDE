use std::path::Path;

fn main() {
    let sidecar = Path::new("binaries/s3270-x86_64-pc-windows-msvc.exe");
    if sidecar.is_file() {
        println!("cargo:rerun-if-changed={}", sidecar.display());
    } else {
        eprintln!(
            "cargo:warning=Missing {} — copy from ../../s3270 Suite/s3270.exe",
            sidecar.display()
        );
    }
    tauri_build::build()
}
