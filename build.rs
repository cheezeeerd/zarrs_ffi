use std::{env, path::PathBuf};

fn main() {
    #[cfg(feature = "cbindgen")]
    {
        let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
        let config = cbindgen::Config::from_file("cbindgen.toml").unwrap();
        cbindgen::generate_with_config(&crate_dir, config)
            .unwrap()
            .write_to_file("zarrs.h");
    }

    // inline-c splits flags on whitespace. Pass the library directory separately,
    // including when Cargo builds outside the checkout.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let profile = out.ancestors().nth(3).unwrap(); // <profile>/build/<package>/out
    let (standard, lib, search) = if cfg!(target_env = "msvc") {
        ("/std:c++17", "zarrs_ffi.dll.lib", "LIB")
    } else {
        ("-std=c++17", "-lzarrs_ffi", "LIBRARY_PATH")
    };
    let existing = env::var_os(search);
    let paths = env::join_paths(
        std::iter::once(profile.to_owned()).chain(existing.iter().flat_map(env::split_paths)),
    )
    .unwrap();
    println!(
        "cargo:rustc-env=INLINE_C_RS_{search}={}",
        paths.to_string_lossy()
    );
    println!(
        "cargo:rustc-env=INLINE_C_RS_CFLAGS={standard} -I. -D_DEBUG -D_CRT_SECURE_NO_WARNINGS",
    );
    println!("cargo:rustc-env=INLINE_C_RS_LDFLAGS={lib}");
}
