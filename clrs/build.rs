//! Prepara el enlace de los programas y, en Windows, les pone su icono.

use std::path::PathBuf;
use std::{env, fs};

include!("../windowing/linking.rs");
include!("resources.rs");

fn main() {
    delay_graphics();
    println!("cargo:rerun-if-changed=resources.rs");
    println!("cargo:rerun-if-changed=icon");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let read = |path: &str| fs::read(path).expect("está el archivo");
        let write = |name: &str, content: Vec<u8>| {
            let path = PathBuf::from(env::var_os("OUT_DIR").expect("la da Cargo")).join(name);

            fs::write(&path, content).expect("se puede escribir en la carpeta de Cargo");
            path.display().to_string()
        };
        let look = |name: &str| {
            write(
                &format!("{name}.res"),
                icon_and_manifest(
                    &read(&format!("icon/{name}.ico")),
                    &read("icon/clrs.manifest"),
                ),
            )
        };
        let (own, exported) = (look("clrs"), look("program"));
        let about = write(
            "about.res",
            description("CLRS SDK", env!("CARGO_PKG_VERSION")),
        );

        // Un programa exportado no es CLRS SDK: lleva otro icono, y Windows lo nombra por su archivo.
        println!("cargo:rustc-link-arg-bin=clrs={own}");
        println!("cargo:rustc-link-arg-bin=clrs={about}");
        for base in ["clrs-console", "clrs-gui"] {
            println!("cargo:rustc-link-arg-bin={base}={exported}");
        }
    }
}
