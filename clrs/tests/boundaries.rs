//! Los límites entre las piezas del SDK, según el plan de la 4.0.0:
//!
//! - cada pieza sólo usa las que tiene permitidas;
//! - toda dependencia externa está aprobada, con una licencia compatible con MIT;
//! - nada usa archivos de fuera de este repositorio.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Cada pieza y las que puede usar.
const PIECES: &[(&str, &[&str])] = &[
    ("bytecode", &[]),
    ("catalog", &[]),
    ("clrsc", &["bytecode", "catalog"]),
    ("clrs-vm", &["bytecode", "catalog"]),
    ("language-service", &["catalog", "clrsc"]),
    // Dibuja los componentes que guarda CLRS VM. Es la única que usa bibliotecas de fuera.
    ("windowing", &["clrs-vm"]),
    (
        "clrs",
        &[
            "bytecode",
            "catalog",
            "clrs-vm",
            "clrsc",
            "language-service",
            "windowing",
        ],
    ),
    // Copia los programas ya compilados: no usa ninguna pieza.
    ("installer", &[]),
    // Compara lo que hacen las demás con la 3.0.0. Ninguna la usa: no llega a quien instala el SDK.
    (
        "testkit",
        &[
            "bytecode",
            "catalog",
            "clrs",
            "clrs-vm",
            "clrsc",
            "language-service",
            "windowing",
        ],
    ),
];

/// Las dependencias externas aprobadas: quién las usa, cómo se llaman y su licencia. Al añadir una se comprueban también las
/// de lo que trae.
const EXTERNAL: &[(&str, &str, &str)] = &[
    ("clrs", "libc", "MIT o Apache-2.0"),
    ("clrs", "windows", "MIT o Apache-2.0"),
    ("installer", "windows", "MIT o Apache-2.0"),
    ("windowing", "egui", "MIT o Apache-2.0"),
    ("windowing", "egui-wgpu", "MIT o Apache-2.0"),
    ("windowing", "egui-winit", "MIT o Apache-2.0"),
    ("windowing", "egui_glow", "MIT o Apache-2.0"),
    ("windowing", "egui_system_font_provider", "MIT o Apache-2.0"),
    (
        "windowing",
        "epaint_default_fonts",
        "MIT o Apache-2.0; la letra Hack, MIT",
    ),
    ("windowing", "glow", "MIT, Apache-2.0 o Zlib"),
    ("windowing", "glutin", "Apache-2.0"),
    ("windowing", "glutin-winit", "MIT"),
    ("windowing", "image", "MIT o Apache-2.0"),
    ("windowing", "libc", "MIT o Apache-2.0"),
    ("windowing", "pollster", "MIT o Apache-2.0"),
    ("windowing", "resvg", "MIT o Apache-2.0"),
    ("windowing", "wgpu", "MIT o Apache-2.0"),
    ("windowing", "windows", "MIT o Apache-2.0"),
    ("windowing", "winit", "Apache-2.0"),
    ("windowing", "zbus", "MIT"),
];

fn sdk() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("clrs está dentro del repositorio")
        .to_path_buf()
}

/// Las carpetas de la raíz que tienen un `Cargo.toml`.
fn existing_pieces() -> BTreeSet<String> {
    fs::read_dir(sdk())
        .expect("la raíz se puede leer")
        .map(|entry| entry.expect("la carpeta se puede leer"))
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Los nombres declarados en las secciones de dependencias de un `Cargo.toml`.
fn dependencies(manifest: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut inside = false;

    for line in manifest.lines().map(str::trim) {
        if let Some(section) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            inside = section.ends_with("dependencies");
            // `[dependencies.nombre]` declara una sola dependencia.
            if let Some((_, name)) = section.rsplit_once("dependencies.") {
                names.insert(name.to_owned());
            }
        } else if inside
            // Una lista de rasgos puede ocupar varias líneas.
            && line.starts_with(|first: char| first.is_ascii_alphabetic())
        {
            let name = line.split(['=', '.', ' ']).next().unwrap_or_default();
            names.insert(name.to_owned());
        }
    }

    names
}

/// Los problemas de una pieza que declara estas dependencias.
fn violations(piece: &str, manifest: &str) -> Vec<String> {
    let Some((_, allowed)) = PIECES.iter().find(|(name, _)| *name == piece) else {
        return vec![format!("{piece} no está en la lista de piezas")];
    };

    dependencies(manifest)
        .into_iter()
        .filter(|name| {
            let is_approved = EXTERNAL
                .iter()
                .any(|(user, own, _)| *user == piece && own == name);

            !allowed.contains(&name.as_str()) && !is_approved
        })
        .map(|name| format!("{piece} no puede usar {name}"))
        .collect()
}

/// Si una ruta relativa a `directory` sale del repositorio.
fn leaves_the_sdk(directory: &Path, relative: &str) -> bool {
    let mut depth = directory
        .strip_prefix(sdk())
        .expect("la carpeta está en el repositorio")
        .components()
        .count();

    for component in Path::new(relative).components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 0 => depth -= 1,
            _ => return true,
        }
    }

    false
}

/// Los textos entre comillas que suben de carpeta.
fn upward_paths(source: &str) -> impl Iterator<Item = &str> {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|text| text.starts_with("../"))
}

fn files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("la carpeta se puede leer") {
        let path = entry.expect("el archivo se puede leer").path();

        if path.is_dir() {
            files(&path, found);
        } else if path
            .extension()
            .is_some_and(|kind| kind == "rs" || kind == "toml")
        {
            found.push(path);
        }
    }
}

#[test]
fn each_piece_only_uses_what_it_may() {
    let problems: Vec<_> = existing_pieces()
        .iter()
        .flat_map(|piece| {
            let manifest = fs::read_to_string(sdk().join(piece).join("Cargo.toml"))
                .expect("Cargo.toml se puede leer");
            violations(piece, &manifest)
        })
        .collect();

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn nothing_uses_files_outside_the_sdk() {
    let mut sources = Vec::new();

    for piece in existing_pieces() {
        files(&sdk().join(piece), &mut sources);
    }

    let own = Path::new(file!()).file_name();

    for path in sources.iter().filter(|path| path.file_name() != own) {
        let source = fs::read_to_string(path).expect("el archivo se puede leer");
        let directory = path.parent().expect("el archivo está en una carpeta");

        for relative in upward_paths(&source) {
            assert!(
                !leaves_the_sdk(directory, relative),
                "{} usa {relative}",
                path.display()
            );
        }
    }
}

#[test]
fn the_check_finds_each_kind_of_violation() {
    assert_eq!(
        violations("clrs-vm", "[dependencies]\nclrsc.workspace = true\n"),
        ["clrs-vm no puede usar clrsc"]
    );
    assert_eq!(
        violations(
            "clrsc",
            "[dev-dependencies]\nserde = \"1\"\n[lints]\nworkspace = true\n"
        ),
        ["clrsc no puede usar serde"]
    );
    assert_eq!(
        violations(
            "bytecode",
            "[dependencies.catalog]\npath = \"../catalog\"\n"
        ),
        ["bytecode no puede usar catalog"]
    );
    assert_eq!(
        violations("otra", ""),
        ["otra no está en la lista de piezas"]
    );
    assert!(
        violations(
            "clrsc",
            "[dependencies]\n# nota\nbytecode.workspace = true\n"
        )
        .is_empty()
    );

    let source = sdk().join("clrsc").join("src");

    assert!(leaves_the_sdk(
        &source,
        "../../../clrs-kit-esp/package.json"
    ));
    assert!(!leaves_the_sdk(&source, "../../testkit/hola.clrs"));
    assert_eq!(
        upward_paths("include_str!(\"../a.txt\"); \"b\"").collect::<Vec<_>>(),
        ["../a.txt"]
    );
}
