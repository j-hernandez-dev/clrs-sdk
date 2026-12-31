//! Si un archivo tiene una imagen, sin abrirla entera, y el icono que elige un programa.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Cuánto se mira de un archivo. Un SVG puede empezar con comentarios.
const HEAD: u64 = 4096;

/// Cómo empieza cada clase de imagen.
const SIGNATURES: &[&[u8]] = &[
    b"\x89PNG\r\n\x1a\n",
    b"\xff\xd8\xff",
    b"GIF87a",
    b"GIF89a",
    b"BM",
    // Un icono de Windows.
    b"\0\0\x01\0",
];

/// El icono que eligió un programa, para sus ventanas.
#[derive(Debug, Clone, Default)]
pub struct ChosenIcon {
    /// El archivo, como lo nombró el programa. Nada, si quiere el de CLRS.
    pub file: Option<String>,
    /// Su imagen. Nada, si no hay ninguna o no parece una que se pueda usar.
    pub picture: Option<IconPicture>,
    /// Cambia cada vez que elige uno.
    pub revision: u32,
}

/// De dónde sale la imagen de un icono.
#[derive(Debug, Clone)]
pub enum IconPicture {
    /// De un archivo.
    File(PathBuf),
    /// Del mismo ejecutable, que la lleva dentro.
    Carried(Arc<[u8]>),
}

/// Si un archivo parece una imagen de las que se pueden mostrar.
pub(super) fn is_image(path: &Path) -> bool {
    let mut head = Vec::new();
    let is_read = File::open(path).and_then(|file| file.take(HEAD).read_to_end(&mut head));

    is_read.is_ok()
        && (SIGNATURES.iter().any(|start| head.starts_with(start))
            || String::from_utf8_lossy(&head).contains("<svg"))
}
