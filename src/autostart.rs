use crate::package::is_packaged;
use windows::{
    ApplicationModel::{StartupTask, StartupTaskState},
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
            RegSetKeyValueW,
        },
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{HSTRING, PCWSTR, Result, h, w},
};

/// Programas que Windows abre al iniciar sesión este usuario. No necesita administrador.
const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Finny");

/// Si Windows abrirá este mismo ejecutable; el de otra carpeta no cuenta.
pub fn is_enabled() -> bool {
    if is_packaged() {
        return task().and_then(|task| task.State()).is_ok_and(is_on);
    }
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
    if is_packaged() {
        return set_task(enabled);
    }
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

/// En la tienda no vale el registro: el arranque es una tarea declarada en `AppxManifest.xml`.
fn task() -> Result<StartupTask> {
    StartupTask::GetAsync(h!("Finny"))?.join()
}

fn is_on(state: StartupTaskState) -> bool {
    matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    )
}

fn set_task(enabled: bool) -> Result<()> {
    let task = task()?;
    if !enabled {
        return task.Disable();
    }
    if !is_on(task.RequestEnableAsync()?.join()?) {
        // Si se apagó desde Windows, solo se puede volver a encender desde ahí.
        let page = w!("ms-settings:startupapps");
        unsafe { ShellExecuteW(None, None, page, None, None, SW_SHOWNORMAL) };
    }
    Ok(())
}

/// La ruta va entre comillas por si tiene espacios.
fn command() -> Result<HSTRING> {
    let exe = std::env::current_exe()?;
    Ok(HSTRING::from(format!("\"{}\"", exe.display())))
}
