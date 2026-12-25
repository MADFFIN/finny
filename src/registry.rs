//! Lectura del registro de Windows: listas de juegos y de navegadores.
use windows::{
    Win32::System::Registry::{
        HKEY, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
    },
    core::{HSTRING, PWSTR},
};

/// Nombres de las claves que hay dentro de `path`; ninguno si no existe.
pub fn children(root: HKEY, path: &str) -> Vec<String> {
    let mut names = Vec::new();
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut key).is_err() {
            return names;
        }
        let mut name = [0u16; 256]; // el máximo de Windows, con el cero final
        loop {
            let mut length = name.len() as u32;
            let index = names.len() as u32;
            let buffer = Some(PWSTR(name.as_mut_ptr()));
            if RegEnumKeyExW(key, index, buffer, &mut length, None, None, None, None).is_err() {
                break;
            }
            names.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        let _ = RegCloseKey(key);
    }
    names
}

/// Un texto del registro; con `name` vacío, el valor predeterminado de la clave.
pub fn text(root: HKEY, path: &str, name: &str) -> Option<String> {
    let mut value = [0u16; 1024];
    let mut size = size_of_val(&value) as u32;
    unsafe {
        RegGetValueW(
            root,
            &HSTRING::from(path),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()
        .ok()?;
    }
    let length = (size as usize / 2).saturating_sub(1); // sin el cero final
    Some(String::from_utf16_lossy(&value[..length]))
}
