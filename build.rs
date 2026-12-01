use std::{env, path::PathBuf, process::Command};

// Compiles res/app.rc (the app icon) into a COFF object and links it into the exe.
fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/dumb_stopwatch.ico");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app_res.o");
    let status = Command::new("x86_64-w64-mingw32-windres")
        .current_dir("res")
        .args(["app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("x86_64-w64-mingw32-windres not found");
    assert!(status.success(), "windres failed");

    println!("cargo:rustc-link-arg-bins={}", out.display());

    // ld.lld is called directly, so ask MinGW gcc where its import libraries and libgcc live.
    for lib in ["libkernel32.a", "libgcc.a"] {
        println!("cargo:rustc-link-search=native={}", mingw_lib_dir(lib).display());
    }
}

fn mingw_lib_dir(file: &str) -> PathBuf {
    let out = Command::new("x86_64-w64-mingw32-gcc")
        .arg(format!("-print-file-name={file}"))
        .output()
        .expect("x86_64-w64-mingw32-gcc not found");
    let path = PathBuf::from(String::from_utf8(out.stdout).unwrap().trim());
    assert!(path.is_absolute(), "MinGW could not locate {file}");
    path.parent().unwrap().to_path_buf()
}
