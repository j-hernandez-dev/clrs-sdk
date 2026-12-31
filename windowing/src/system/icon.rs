//! El icono de las ventanas: el que eligió el programa o, si no eligió ninguno, el de los hechos con CLRS, que no es el del SDK.

use std::sync::{Arc, OnceLock};

use clrs_vm::gui::{ChosenIcon, IconPicture};
use image::RgbaImage;
use winit::window::Icon;

use crate::app_icon::AppIcon;

/// Lo que mide cada uno.
#[cfg(any(windows, test))]
const SMALL: u32 = 32;
const LARGE: u32 = 128;

/// Los de una ventana. Sin ellos, se abre igual.
#[derive(Debug)]
pub struct Icons {
    /// El de la barra de título. En X11 hay uno solo, y es el grande.
    #[cfg(any(windows, test))]
    pub small: Option<Icon>,
    /// El de la barra de tareas y el del cambio de una ventana a otra.
    pub large: Option<Icon>,
}

impl Icons {
    /// Los de un programa. Si su imagen no se puede usar lo dice, y da los de CLRS.
    pub fn of(chosen: &ChosenIcon) -> Arc<Self> {
        let Some(file) = &chosen.file else {
            return Self::own();
        };
        let content = match &chosen.picture {
            None => None,
            Some(IconPicture::Carried(content)) => Some(content.to_vec()),
            Some(IconPicture::File(path)) => std::fs::read(path).ok(),
        };

        content.and_then(|content| AppIcon::read(&content)).map_or_else(
            || {
                eprintln!(
                    "Aviso: «{file}» no se puede usar como icono: no existe, o no es una imagen PNG, JPEG, GIF, BMP, ICO o \
                     SVG. Se usa el de CLRS."
                );
                Self::own()
            },
            |icon| {
                Arc::new(Self {
                    #[cfg(any(windows, test))]
                    small: ready(icon.square(SMALL)),
                    large: ready(icon.square(LARGE)),
                })
            },
        )
    }

    /// Los de CLRS.
    fn own() -> Arc<Self> {
        static OWN: OnceLock<Arc<Icons>> = OnceLock::new();

        Arc::clone(OWN.get_or_init(|| {
            Arc::new(Self {
                #[cfg(any(windows, test))]
                small: read(include_bytes!("../../icon/program-32.png")),
                large: read(include_bytes!("../../icon/program-128.png")),
            })
        }))
    }
}

fn read(bytes: &[u8]) -> Option<Icon> {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()
        .and_then(|picture| ready(picture.into_rgba8()))
}

fn ready(picture: RgbaImage) -> Option<Icon> {
    let (width, height) = picture.dimensions();

    Icon::from_rgba(picture.into_raw(), width, height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_that_cannot_be_used_leaves_the_own_icon() {
        let own = Icons::own();
        let of = |picture: Option<&[u8]>| {
            Icons::of(&ChosenIcon {
                file: Some("logo.png".to_owned()),
                picture: picture.map(|content| IconPicture::Carried(content.into())),
                revision: 1,
            })
        };

        assert!(own.small.is_some() && own.large.is_some());
        assert!(Arc::ptr_eq(&own, &Icons::of(&ChosenIcon::default())));
        assert!(Arc::ptr_eq(&own, &of(None)));
        // Empieza como una imagen, pero está rota.
        assert!(Arc::ptr_eq(&own, &of(Some(b"\x89PNG\r\n\x1a\n"))));

        let other = of(Some(include_bytes!("../../icon/program-128.png")));

        assert!(!Arc::ptr_eq(&own, &other));
        assert!(other.small.is_some() && other.large.is_some());
    }
}
