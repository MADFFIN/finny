use windows::{
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
            RegSetKeyValueW,
        },
    },
    core::{HSTRING, PCWSTR, Result, w},
};

/// Programas que Windows abre al iniciar sesión este usuario. No necesita administrador.
const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Finny");

/// Si Windows abrirá este mismo ejecutable; el de otra carpeta no cuenta.
pub fn is_enabled() -> bool {
    let mut value = [0u16; 1024];
    let mut size = size_of_val(&value) as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    let length = (size as usize / 2).saturating_sub(1); // sin el cero final
    result.is_ok() && command().is_ok_and(|command| command[..] == value[..length])
}

pub fn set(enabled: bool) -> Result<()> {
    unsafe {
        if enabled {
            let command = command()?;
            let size = (command.len() as u32 + 1) * 2; // con el cero final
            let data = Some(command.as_ptr().cast());
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, data, size).ok()
        } else {
            let result = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
            if result == ERROR_FILE_NOT_FOUND {
                return Ok(());
            }
            result.ok()
        }
    }
}

/// La ruta va entre comillas por si tiene espacios.
fn command() -> Result<HSTRING> {
    let exe = std::env::current_exe()?;
    Ok(HSTRING::from(format!("\"{}\"", exe.display())))
}
