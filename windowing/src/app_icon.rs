//! La imagen que un programa usa como icono: cualquiera que se pueda abrir, a la medida que pida cada sitio.

use std::io::Cursor;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::{self, FilterType};
use image::{ExtendedColorType, ImageFormat, ImageReader, RgbaImage};

use crate::view::pictures::{draw, read_drawing};

/// Lo más grande que se guarda, en cada dirección. Un icono nunca es mayor que 256.
const LARGEST: u32 = 1024;
/// Los tamaños que lleva un ejecutable de Windows.
const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, CARRIED];
/// Lo más grande que lleva dentro un ejecutable para sus ventanas.
const CARRIED: u32 = 256;

/// Una imagen con la que se hace un icono.
#[derive(Debug, Clone)]
pub struct AppIcon {
    /// Con el color multiplicado por su opacidad: así, al reducirla, el borde no se mezcla con el color de lo transparente.
    picture: RgbaImage,
}

impl AppIcon {
    /// Lee un archivo PNG, JPEG, GIF, BMP, ICO o SVG. Nada, si no se puede abrir.
    pub fn read(content: &[u8]) -> Option<Self> {
        let picture = ImageReader::new(Cursor::new(content))
            .with_guessed_format()
            .ok()
            .and_then(|reader| reader.decode().ok());

        if let Some(picture) = picture {
            let mut picture = picture.into_rgba8();

            multiply(&mut picture);
            if picture.width().max(picture.height()) > LARGEST {
                let (width, height) = fitting(&picture, LARGEST);

                picture = imageops::thumbnail(&picture, width, height);
            }
            return Some(Self { picture });
        }

        let drawing = read_drawing(content)?;
        let size = drawing.size();
        let scale = LARGEST as f32 / size.width().max(size.height());
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "va de 1 a LARGEST"
        )]
        let [width, height] =
            [size.width(), size.height()].map(|side| (side * scale).round().max(1.0) as usize);
        let canvas = draw(&drawing, [width, height])?;

        // Ya viene multiplicado.
        RgbaImage::from_raw(canvas.width(), canvas.height(), canvas.take())
            .map(|picture| Self { picture })
    }

    /// Un cuadrado de ese lado, con la imagen entera en el centro.
    pub(crate) fn square(&self, side: u32) -> RgbaImage {
        let mut square = RgbaImage::new(side, side);
        let picture = self.resized(side);

        imageops::replace(
            &mut square,
            &picture,
            i64::from((side - picture.width()) / 2),
            i64::from((side - picture.height()) / 2),
        );
        divide(&mut square);
        square
    }

    /// Un PNG para llevarlo dentro de un ejecutable. No se amplía: ya se hará al usarlo.
    pub fn to_png(&self) -> Option<Vec<u8>> {
        let longest = self.picture.width().max(self.picture.height());
        let mut picture = self.resized(longest.min(CARRIED));
        let mut content = Cursor::new(Vec::new());

        divide(&mut picture);
        picture.write_to(&mut content, ImageFormat::Png).ok()?;
        Some(content.into_inner())
    }

    /// Un archivo `.ico`, con todos los tamaños que usa Windows.
    pub fn to_ico(&self) -> Option<Vec<u8>> {
        let frames: Vec<_> = SIZES
            .into_iter()
            .map(|side| {
                IcoFrame::as_png(
                    self.square(side).as_raw(),
                    side,
                    side,
                    ExtendedColorType::Rgba8,
                )
            })
            .collect::<Result<_, _>>()
            .ok()?;
        let mut content = Vec::new();

        IcoEncoder::new(&mut content).encode_images(&frames).ok()?;
        Some(content)
    }

    /// La imagen con esa medida en su lado más largo.
    fn resized(&self, longest: u32) -> RgbaImage {
        let (width, height) = fitting(&self.picture, longest);

        if (width, height) == self.picture.dimensions() {
            return self.picture.clone();
        }

        let filter = if width > self.picture.width() {
            FilterType::CatmullRom
        } else {
            FilterType::Lanczos3
        };

        imageops::resize(&self.picture, width, height, filter)
    }
}

/// Lo que mide una imagen si su lado más largo mide `longest`, sin deformarla.
fn fitting(picture: &RgbaImage, longest: u32) -> (u32, u32) {
    let own = u64::from(picture.width().max(picture.height()).max(1));
    let side = |side: u32| {
        let side = (u64::from(side) * u64::from(longest) + own / 2) / own;

        u32::try_from(side).unwrap_or(longest).max(1)
    };

    (side(picture.width()), side(picture.height()))
}

fn multiply(picture: &mut RgbaImage) {
    for pixel in picture.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;
        let scaled = |color: u8| {
            let color = (u16::from(color) * u16::from(alpha) + 127) / 255;

            u8::try_from(color).unwrap_or(u8::MAX)
        };

        pixel.0 = [scaled(red), scaled(green), scaled(blue), alpha];
    }
}

/// Lo contrario. Al ampliar o reducir, un color puede pasarse un poco de su opacidad.
fn divide(picture: &mut RgbaImage) {
    for pixel in picture.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;

        if alpha == 0 {
            pixel.0 = [0; 4];
            continue;
        }

        let whole = |color: u8| {
            let color = (u16::from(color) * 255 + u16::from(alpha) / 2) / u16::from(alpha);

            u8::try_from(color).unwrap_or(u8::MAX)
        };

        pixel.0 = [whole(red), whole(green), whole(blue), alpha];
    }
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    const RED: Rgba<u8> = Rgba([200, 30, 10, 255]);

    fn encoded(picture: &RgbaImage, format: ImageFormat) -> Vec<u8> {
        let mut content = Cursor::new(Vec::new());

        picture.write_to(&mut content, format).expect("se puede");
        content.into_inner()
    }

    #[test]
    fn a_picture_of_any_size_fits_whole_in_a_square() {
        for (width, height) in [(16, 16), (640, 160), (90, 900), (2000, 1300)] {
            let icon = AppIcon::read(&encoded(
                &RgbaImage::from_pixel(width, height, RED),
                ImageFormat::Png,
            ))
            .expect("es una imagen");

            for side in SIZES {
                let square = icon.square(side);
                let painted = square.pixels().filter(|pixel| pixel.0[3] > 0).count();
                let (inside, outside) =
                    (square.get_pixel(side / 2, side / 2), square.get_pixel(0, 0));

                assert_eq!(square.dimensions(), (side, side));
                assert_eq!(inside, &RED, "{width} × {height}, {side}");
                assert_eq!(
                    outside.0[3] == 0,
                    width != height,
                    "{width} × {height}, {side}"
                );
                assert!(painted >= side as usize);
            }
        }
    }

    /// Lo transparente suele ser negro por dentro, y no debe oscurecer el borde.
    #[test]
    fn the_edge_keeps_its_color() {
        let mut picture = RgbaImage::new(400, 400);

        for (x, y, pixel) in picture.enumerate_pixels_mut() {
            if (x + y) % 7 > 2 {
                *pixel = RED;
            }
        }

        let icon = AppIcon::read(&encoded(&picture, ImageFormat::Png)).expect("es una imagen");

        for pixel in icon.square(32).pixels().filter(|pixel| pixel.0[3] > 40) {
            for (color, wanted) in pixel.0.iter().zip(RED.0).take(3) {
                assert!(color.abs_diff(wanted) <= 6, "{pixel:?}");
            }
        }
    }

    #[test]
    fn every_format_is_read_and_anything_else_is_not() {
        let picture = RgbaImage::from_pixel(64, 64, RED);

        for format in [
            ImageFormat::Png,
            ImageFormat::Gif,
            ImageFormat::Bmp,
            ImageFormat::Ico,
        ] {
            let icon = AppIcon::read(&encoded(&picture, format)).expect("es una imagen");

            assert_eq!(icon.square(48).get_pixel(24, 24), &RED, "{format:?}");
        }

        let drawing = br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="#c81e0a"/></svg>"##;
        let icon = AppIcon::read(drawing).expect("es un dibujo");

        assert_eq!(icon.square(64).get_pixel(32, 32), &RED);
        assert_eq!(icon.square(64).get_pixel(32, 2).0[3], 0);

        for content in [&b""[..], b"hola", b"\x89PNG\r\n\x1a\nroto", b"<svg>"] {
            assert!(AppIcon::read(content).is_none());
        }
    }

    #[test]
    fn what_an_executable_carries_can_be_read_again() {
        let icon = AppIcon::read(&encoded(
            &RgbaImage::from_pixel(700, 350, RED),
            ImageFormat::Png,
        ))
        .expect("es una imagen");
        let carried = image::load_from_memory(&icon.to_png().expect("se puede")).expect("es PNG");
        let file = icon.to_ico().expect("se puede");

        assert_eq!((carried.width(), carried.height()), (256, 128));
        assert_eq!(usize::from(file[4]), SIZES.len());
        assert!(AppIcon::read(&file).is_some());
    }
}
