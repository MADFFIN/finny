//! Idioma de lo que lee el usuario: español o inglés.
use std::{
    fs, io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// El texto en el idioma elegido.
pub fn tr<T>(spanish: T, english: T) -> T {
    if is_english() { english } else { spanish }
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Usa el idioma guardado en `file`. La primera vez lo elige y lo guarda.
pub fn load(file: &Path, name_file: &Path) {
    let saved = fs::read_to_string(file).unwrap_or_default();
    let windows = unsafe { GetUserDefaultUILanguage() };
    let english = choose(saved.trim(), name_file.exists(), windows);
    ENGLISH.store(english, Ordering::Relaxed);
    if !file.exists()
        && let Err(error) = save(file, english)
    {
        eprintln!("no se pudo guardar el idioma: {error}");
    }
}

/// Cambia el idioma al momento y lo recuerda.
pub fn save(file: &Path, english: bool) -> io::Result<()> {
    ENGLISH.store(english, Ordering::Relaxed);
    fs::write(file, tr("es", "en"))
}

/// Si toca en inglés. `used` es que ya usaba Finny: hasta la 0.6.0 solo hablaba español, y al
/// actualizarse no debe cambiarle el idioma.
fn choose(saved: &str, used: bool, windows: u16) -> bool {
    const SPANISH: u16 = 0x0A; // los 10 bits bajos son el idioma y los demás, el país
    match saved {
        "en" => true,
        "es" => false,
        _ => !used && windows & 0x3FF != SPANISH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_like_windows_unless_told_otherwise() {
        let (mexico, spain, usa) = (0x080A, 0x0C0A, 0x0409);
        assert!(!choose("", false, mexico));
        assert!(!choose("", false, spain));
        assert!(choose("", false, usa));
        assert!(!choose("", true, usa));
        assert!(choose("en", true, mexico));
        assert!(!choose("es", false, usa));
    }
}
