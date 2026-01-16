use std::env;
use std::path::PathBuf;

use quest_build_helper::qpm;

// without lib|.so prefix/suffix
const SCOTLAND2_LIB_NAME: &str = "sl2.debug";

const SCOTLAND2_PACKAGE_NAME: &str = "scotland2";
const SCOTLAND2_HEADER: &str = "modloader.h";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    // run qpm restore
    let qpm_out = qpm::restore(&manifest_path, true).expect("Failed to restore dependencies");

    let headers_path = qpm_out.join("extern").join("includes");
    let libs_path = qpm_out.join("extern").join("libs");

    // let bin_path = libs_path.join(SCOTLAND2_LIB_NAME);
    // assert!(bin_path.with_extension("so").exists(), "lib_path does not exist: {}", bin_path.display());

    eprintln!(
        "Generating bindings for scotland2 {}",
        headers_path.display()
    );
    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.

    // if std::env::var("RUST_BINDGEN").is_ok() {
    let mut builder = bindgen::Builder::default()
        // The input header we would like to generate
        // bindings for.
        // .header(header_path.to_str().unwrap())
        .generate_cstr(true)
        .clang_arg("-includestdint.h")
        .clang_arg("-includestdbool.h")
        .clang_arg("-includestddef.h")
        .clang_arg(format!("-isystem{}", headers_path.display()))
        .header(
            manifest_path
                .join("wrapper.h")
                .to_string_lossy()
                .to_string(),
        )
        // Tell cargo to invalidate the built crate whenever any of the
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

        // add this clang arg to stub jni.h on non-android targets
    if !cfg!(target_os = "android") {
        builder = builder.clang_arg("-isystem./");
    }

    let bindings = builder
        // Finish the builder and generate the bindings.
        .generate()
        // Unwrap the Result and panic on failure.
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    bindings
        .write_to_file(qpm_out.join("bindings.rs"))
        .expect("Couldn't write bindings!");
    // }

    if cfg!(feature = "link") {
        // Tell cargo to look for shared libraries in the specified directory
        println!("cargo:rustc-link-search={}", libs_path.display());

        // Tell cargo to tell rustc to link the system bzip2
        // shared library.
        println!("cargo:rustc-link-lib={SCOTLAND2_LIB_NAME}");
    }
    Ok(())
}
