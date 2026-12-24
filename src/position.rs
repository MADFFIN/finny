use std::{fs, path::Path};
use windows::Win32::Foundation::{POINT, RECT};

/// Posición guardada, o `None` si aún no hay o el archivo no se entiende.
pub fn load(file: &Path) -> Option<POINT> {
    parse(&fs::read_to_string(file).ok()?)
}

pub fn save(file: &Path, position: POINT) -> std::io::Result<()> {
    fs::write(file, format!("{} {}\n", position.x, position.y))
}

fn parse(text: &str) -> Option<POINT> {
    let (x, y) = text.trim().split_once(' ')?;
    Some(POINT {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}

/// Mete el recuadro entero dentro de `area`.
pub fn clamp(rect: RECT, area: RECT) -> POINT {
    let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
    POINT {
        x: rect.left.min(area.right - width).max(area.left),
        y: rect.top.min(area.bottom - height).max(area.top),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn saved_position_survives_a_reload() {
        let file = std::env::temp_dir().join(format!("finny-test-{}.txt", std::process::id()));
        // Un monitor a la izquierda del principal tiene coordenadas negativas.
        save(&file, POINT { x: -300, y: 40 }).unwrap();
        let loaded = load(&file);
        fs::remove_file(&file).unwrap();
        assert_eq!(loaded, Some(POINT { x: -300, y: 40 }));
    }

    #[test]
    fn ignores_missing_or_broken_files() {
        assert_eq!(load(Path::new("no-existe.txt")), None);
        for text in ["", "12", "a b", "1 2 3"] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn clamps_to_the_monitor() {
        let monitor = rect(2560, 0, 4480, 1080);
        let inside = rect(3000, 500, 3128, 628);
        assert_eq!(clamp(inside, monitor), POINT { x: 3000, y: 500 });
        let past_corner = rect(4400, 1000, 4528, 1128);
        assert_eq!(clamp(past_corner, monitor), POINT { x: 4352, y: 952 });
        let before_corner = rect(2500, -50, 2628, 78);
        assert_eq!(clamp(before_corner, monitor), POINT { x: 2560, y: 0 });
    }
}
