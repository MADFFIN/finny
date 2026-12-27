use std::{error::Error, io::Cursor};
use windows::{Win32::Graphics::Gdi::*, core};

/// Imagen lista para `UpdateLayeredWindow`: 0xAARRGGBB con el color premultiplicado por el alfa.
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Sprite {
    /// Carga un PNG con `count` fotogramas iguales en fila.
    pub fn load_strip(png: &[u8], count: usize, scale: usize) -> Result<Vec<Self>, Box<dyn Error>> {
        let mut decoder = png::Decoder::new(Cursor::new(png));
        decoder.set_transformations(
            png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
        );
        let mut reader = decoder.read_info()?;
        let mut data = vec![
            0;
            reader
                .output_buffer_size()
                .ok_or("imagen demasiado grande")?
        ];
        let info = reader.next_frame(&mut data)?;
        data.truncate(info.buffer_size());

        let pixels: Vec<u32> = match info.color_type {
            png::ColorType::Rgba => data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| premultiply(p[0], p[1], p[2], p[3]))
                .collect(),
            // Algunos editores guardan en escala de grises un dibujo en blanco y negro.
            png::ColorType::GrayscaleAlpha => data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| premultiply(p[0], p[0], p[0], p[1]))
                .collect(),
            other => return Err(format!("formato de color no admitido: {other:?}").into()),
        };

        let width = info.width as usize;
        if count == 0 || !width.is_multiple_of(count) {
            return Err(
                format!("{width} píxeles de ancho no se reparten en {count} fotogramas").into(),
            );
        }
        Ok((0..count)
            .map(|index| {
                let frame = frame(&pixels, width, count, index);
                Self::scaled(&frame, width / count, scale)
            })
            .collect())
    }

    /// Todo transparente.
    pub fn blank(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }

    pub fn scaled(pixels: &[u32], width: usize, scale: usize) -> Self {
        Self {
            width: width * scale,
            height: pixels.len() / width * scale,
            pixels: upscale(pixels, width, scale),
        }
    }

    /// Pinta `other` encima. Los dibujos no tienen medias transparencias: tapa o no tapa.
    /// Lo que se sale no se pinta.
    pub fn put(&mut self, other: &Self, left: i32, top: i32) {
        let (width, height) = (self.width as i32, self.height as i32);
        for (row, y) in other.pixels.chunks_exact(other.width).zip(top..height) {
            for (&new, x) in row.iter().zip(left..width) {
                if new != 0 && x >= 0 && y >= 0 {
                    self.pixels[(y * width + x) as usize] = new;
                }
            }
        }
    }

    /// Filas transparentes que hay por encima del dibujo.
    pub fn headroom(&self) -> usize {
        let first = self.pixels.iter().position(|&pixel| pixel != 0);
        first.unwrap_or(0) / self.width
    }

    /// Copia el dibujo a un mapa de bits de Windows, que hay que borrar con `DeleteObject`.
    pub unsafe fn bitmap(&self) -> core::Result<(HBITMAP, *mut u32)> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: self.width as i32,
                biHeight: -(self.height as i32), // negativo: la primera fila es la de arriba
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        unsafe {
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            std::ptr::copy_nonoverlapping(self.pixels.as_ptr(), bits.cast(), self.pixels.len());
            Ok((bitmap, bits.cast()))
        }
    }

    /// Presta el dibujo como origen para las funciones de pintar de Windows.
    pub unsafe fn with_dc<T>(&self, paint: impl FnOnce(HDC) -> core::Result<T>) -> core::Result<T> {
        unsafe {
            let (bitmap, _) = self.bitmap()?;
            let dc = CreateCompatibleDC(None);
            let previous = SelectObject(dc, bitmap.into());
            let result = paint(dc);
            SelectObject(dc, previous);
            let _ = DeleteDC(dc);
            let _ = DeleteObject(bitmap.into());
            result
        }
    }
}

/// Recorta el fotograma `index` de una tira de `count`.
fn frame(pixels: &[u32], width: usize, count: usize, index: usize) -> Vec<u32> {
    let frame_width = width / count;
    pixels
        .chunks_exact(width)
        .flat_map(|row| &row[index * frame_width..][..frame_width])
        .copied()
        .collect()
}

fn premultiply(r: u8, g: u8, b: u8, a: u8) -> u32 {
    let mul = |c: u8| (c as u32 * a as u32 + 127) / 255;
    (a as u32) << 24 | mul(r) << 16 | mul(g) << 8 | mul(b)
}

fn upscale(pixels: &[u32], width: usize, scale: usize) -> Vec<u32> {
    pixels
        .chunks_exact(width)
        .flat_map(|row| std::iter::repeat_n(row, scale))
        .flat_map(|row| row.iter().flat_map(|&p| std::iter::repeat_n(p, scale)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplies_color_by_alpha() {
        assert_eq!(premultiply(255, 128, 0, 255), 0xFFFF8000);
        assert_eq!(premultiply(255, 128, 0, 128), 0x80804000);
        assert_eq!(premultiply(255, 255, 255, 0), 0);
    }

    #[test]
    fn upscales_without_mixing_pixels() {
        assert_eq!(
            upscale(&[1, 2, 3, 4], 2, 2),
            [1, 1, 2, 2, 1, 1, 2, 2, 3, 3, 4, 4, 3, 3, 4, 4]
        );
    }

    #[test]
    fn puts_a_drawing_on_top_of_another() {
        let sprite = |width, pixels: &[u32]| Sprite {
            width,
            height: pixels.len() / width,
            pixels: pixels.into(),
        };
        let mut under = sprite(3, &[1, 1, 1, 1, 1, 1]);
        under.put(&sprite(2, &[7, 0]), 1, 1);
        assert_eq!(under.pixels, [1, 1, 1, 1, 7, 1]);
        under.put(&sprite(2, &[8, 9, 8, 9]), -1, 1); // se sale por la izquierda y por abajo
        under.put(&sprite(2, &[5, 5, 6, 6]), 2, -1); // y por la derecha y por arriba
        assert_eq!(under.pixels, [1, 1, 6, 9, 7, 1]);
    }

    #[test]
    fn cuts_frames_from_a_strip() {
        let strip = [1, 2, 3, 4, 5, 6, 7, 8]; // dos filas, dos fotogramas de 2×2
        assert_eq!(frame(&strip, 4, 2, 0), [1, 2, 5, 6]);
        assert_eq!(frame(&strip, 4, 2, 1), [3, 4, 7, 8]);
    }

    #[test]
    fn rejects_a_strip_that_does_not_divide_evenly() {
        let png = include_bytes!("../characters/panda/awake.png");
        assert!(Sprite::load_strip(png, 3, 1).is_err());
        assert!(Sprite::load_strip(png, 0, 1).is_err());
    }
}
