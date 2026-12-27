use crate::{position, sprite::Sprite};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*},
    core::{Result, w},
};

/// Lo que sobresalen los bultos de la nube alrededor del texto.
const PUFF: usize = 7;
/// Alto de las dos bolitas que la unen con Finny.
const TAIL: usize = 9;

const LINE: u32 = 0xFF2A2440;
const WHITE: u32 = 0xFFFAFAF8;
const SHADE: u32 = 0xFFCEC8E4;

/// Texto en píxeles sueltos, sin suavizar, para ampliarlo como un sprite más.
struct Text {
    width: usize,
    height: usize,
    ink: Vec<bool>,
}

/// Dibuja la nube de `finny` con `text` y dice dónde va.
pub unsafe fn compose(
    finny: RECT,
    monitor: RECT,
    text: &str,
    scale: usize,
) -> Result<(POINT, Sprite)> {
    let text = unsafe { render(text)? };
    let (width, height) = size(&text);
    let (w, h) = ((width * scale) as i32, (height * scale) as i32);
    let center = (finny.left + finny.right) / 2;
    // Si no cabe encima, sale debajo.
    let below = finny.top - h < monitor.top;
    let left = center - w / 2;
    let top = if below { finny.bottom } else { finny.top - h };
    let place = position::clamp(
        RECT {
            left,
            top,
            right: left + w,
            bottom: top + h,
        },
        monitor,
    );
    let tail = (center - place.x).max(0) as usize / scale;
    Ok((place, cloud(&text, tail, below, scale)))
}

/// Lo que miden las nubes con la frase más larga. Solo la pasa un saludo con un nombre muy largo.
pub fn usual_size(scale: usize) -> (usize, usize) {
    // 13 es el alto de la letra.
    (190 * scale, (13 + 2 * (PUFF + 1) + TAIL) * scale)
}

fn size(text: &Text) -> (usize, usize) {
    // El punto de más a cada lado es el contorno.
    (
        text.width + 8 + 2 * (PUFF + 1),
        text.height + 2 * (PUFF + 1) + TAIL,
    )
}

/// Dibuja la nube. `tail` es la columna de las bolitas; con `below` van hacia arriba.
fn cloud(text: &Text, tail: usize, below: bool, scale: usize) -> Sprite {
    let (width, height) = size(text);
    let edge = (PUFF + 1) as f32;
    let (right, bottom) = (width as f32 - edge, (height - TAIL) as f32 - edge);
    let mut circles = Vec::new();
    let puffs = ((right - edge) / 9.0).round().max(2.0) as usize;
    for i in 0..=puffs {
        let x = edge + (right - edge) * i as f32 / puffs as f32;
        let (a, b) = if i % 2 == 0 { (5.5, 7.0) } else { (7.0, 5.5) };
        circles.extend([(x, edge, a), (x, bottom, b)]);
    }
    let tail = (tail as f32).clamp(edge, right);
    circles.extend([
        (tail, (height - TAIL) as f32 + 2.0, 2.7),
        (tail, height as f32 - 3.0, 1.6),
    ]);
    let inside = |x: i32, y: i32| {
        let y = if below { height as i32 - 1 - y } else { y };
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        ((edge..right).contains(&x) && (edge..bottom).contains(&y))
            || circles
                .iter()
                .any(|&(cx, cy, r)| (x - cx).powi(2) + (y - cy).powi(2) <= r * r)
    };
    let mut pixels = vec![0; width * height];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = ((i % width) as i32, (i / width) as i32);
        *pixel = if inside(x, y) {
            if inside(x, y + 1) && inside(x, y + 2) {
                WHITE
            } else {
                SHADE
            }
        } else if inside(x - 1, y) || inside(x + 1, y) || inside(x, y - 1) || inside(x, y + 1) {
            LINE
        } else {
            0
        };
    }
    let left = (width - text.width) / 2;
    let top = PUFF + 1 + if below { TAIL } else { 0 };
    for (i, _) in text.ink.iter().enumerate().filter(|(_, ink)| **ink) {
        pixels[(top + i / text.width) * width + left + i % text.width] = LINE;
    }
    Sprite::scaled(&pixels, width, scale)
}

unsafe fn render(text: &str) -> Result<Text> {
    unsafe {
        let text: Vec<u16> = text.encode_utf16().collect();
        let dc = CreateCompatibleDC(None);
        let font = CreateFontW(
            -11,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            NONANTIALIASED_QUALITY,
            0,
            w!("Tahoma"),
        );
        let old_font = SelectObject(dc, font.into());
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, &text, &mut size);
        let (width, height) = (size.cx.max(1), size.cy.max(1));
        let blank = Sprite {
            width: width as usize,
            height: height as usize,
            pixels: vec![0; (width * height) as usize],
        };
        let result = blank.bitmap().map(|(bitmap, bits)| {
            let old_bitmap = SelectObject(dc, bitmap.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xFFFFFF));
            let _ = TextOutW(dc, 0, 0, &text);
            let _ = GdiFlush(); // termina de pintar antes de leer los píxeles
            let ink = std::slice::from_raw_parts(bits, blank.pixels.len())
                .iter()
                .map(|pixel| pixel & 0xFFFFFF != 0)
                .collect();
            SelectObject(dc, old_bitmap);
            let _ = DeleteObject(bitmap.into());
            Text {
                width: blank.width,
                height: blank.height,
                ink,
            }
        });
        SelectObject(dc, old_font);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_phrases_fit_in_the_usual_size() {
        let phrases = [
            "Llevas 2 horas, ¿descansas?",
            "¡Buenas noches, M4DFFIN!",
            "2 hours already. Break?",
            "Everything is spinning…",
            "I can read your chat now!",
        ];
        for phrase in phrases {
            let (width, height) = size(&unsafe { render(phrase).unwrap() });
            assert!(width <= usual_size(1).0, "{phrase}: {width}");
            assert_eq!(height, usual_size(1).1);
        }
    }

    #[test]
    fn draws_the_whole_cloud_inside_its_frame() {
        for text in ["¡Hola!", "¡Hola, WWWWWWWWWWWWWWWWWWWWWWWW!"] {
            let text = unsafe { render(text).unwrap() };
            assert!(text.ink.contains(&true));
            let (width, height) = size(&text);
            for (tail, below) in [(0, false), (width / 2, true), (width * 2, false)] {
                let sprite = cloud(&text, tail, below, 1);
                assert_eq!((sprite.width, sprite.height), (width, height));
                // El relleno nunca toca el borde: el contorno sale siempre entero.
                let edge = |i: usize| {
                    let (x, y) = (i % width, i / width);
                    x == 0 || y == 0 || x == width - 1 || y == height - 1
                };
                let cut = |(i, &p): (usize, &u32)| edge(i) && (p == WHITE || p == SHADE);
                assert!(!sprite.pixels.iter().enumerate().any(cut));
            }
        }
    }
}
