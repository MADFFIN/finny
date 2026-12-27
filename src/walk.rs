//! El paseo: hacia dónde y hasta dónde, sin acercarse al ratón.
use windows::Win32::Foundation::{POINT, RECT};

/// Píxeles del dibujo que avanza en cada fotograma: con otros, los pies resbalan.
pub const PACE: i32 = 3;
/// Por menos fotogramas no merece la pena salir.
const LEAST_STEPS: i32 = 12;

/// Hasta qué `left` pasear, o `None` si no hay sitio o el ratón está cerca. `pace` son los
/// píxeles de pantalla de cada fotograma.
pub fn goal(finny: RECT, area: RECT, mouse: POINT, pace: i32, random: u64) -> Option<i32> {
    let wanted = 16 + 8 * (random % 3) as i32;
    let width = finny.right - finny.left;
    // Antes, el lado contrario al ratón.
    let first = if mouse.x < finny.left + width / 2 {
        1
    } else {
        -1
    };
    [first, -first].into_iter().find_map(|side| {
        let room = if side > 0 {
            area.right - finny.right
        } else {
            finny.left - area.left
        };
        let steps = wanted.min(room / pace);
        let far = side * steps * pace;
        let path = RECT {
            left: finny.left + far.min(0),
            right: finny.right + far.max(0),
            ..finny
        };
        (steps >= LEAST_STEPS && !near(mouse, path, width)).then_some(finny.left + far)
    })
}

/// Si el ratón está dentro de `rect` o a menos de `margin`.
pub fn near(mouse: POINT, rect: RECT, margin: i32) -> bool {
    (rect.left - margin..rect.right + margin).contains(&mouse.x)
        && (rect.top - margin..rect.bottom + margin).contains(&mouse.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    fn go(left: i32, mouse: (i32, i32), random: u64) -> Option<i32> {
        let finny = RECT {
            left,
            top: 944,
            right: left + 112,
            bottom: 1080,
        };
        let mouse = POINT {
            x: mouse.0,
            y: mouse.1,
        };
        goal(finny, AREA, mouse, 6, random).map(|goal| goal - left)
    }

    #[test]
    fn walks_away_from_the_mouse() {
        assert_eq!(go(900, (100, 1000), 0), Some(96));
        assert_eq!(go(900, (1800, 1000), 2), Some(-192));
    }

    #[test]
    fn in_a_corner_it_goes_the_other_way_only_if_the_mouse_is_far() {
        assert_eq!(go(1808, (300, 300), 0), Some(-96));
        assert_eq!(go(1808, (1650, 1000), 0), None);
        // Al mismo lado, pero muy por encima.
        assert_eq!(go(1808, (1650, 300), 0), Some(-96));
    }

    #[test]
    fn stays_inside_the_monitor_and_still_under_the_mouse() {
        // Caben 15 pasos de los 32 que querría.
        assert_eq!(go(1718, (100, 100), 2), Some(90));
        for left in 0..=1808 {
            let end = left + go(left, (960, 100), left as u64).unwrap();
            assert!((0..=1808).contains(&end));
        }
        assert_eq!(go(900, (950, 1000), 0), None);
    }
}
