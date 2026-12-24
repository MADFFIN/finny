use crate::character::Entry;
use windows::{
    Win32::{Foundation::*, UI::Shell::*, UI::WindowsAndMessaging::*},
    core::{HSTRING, Result, w},
};

/// Mensaje que recibe la ventana cuando se usa el ratón sobre el icono.
pub const WM_TRAY: u32 = WM_APP + 1;

/// Pone el icono en la bandeja (`NIM_ADD`) o cambia el que ya está (`NIM_MODIFY`).
pub unsafe fn set_icon(hwnd: HWND, png: &[u8], action: NOTIFY_ICON_MESSAGE) {
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON);
        let icon = CreateIconFromResourceEx(png, true, 0x0003_0000, size, size, LR_DEFAULTCOLOR)
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default();
        let mut data = NOTIFYICONDATAW {
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: icon,
            ..id(hwnd)
        };
        let tip = w!("Finny by M4DFFIN");
        data.szTip[..tip.len()].copy_from_slice(tip.as_wide());
        // Si el Explorador aún no está listo falla, pero al arrancar avisa con `TaskbarCreated`.
        let _ = Shell_NotifyIconW(action, &data);
        // Windows se queda una copia del icono.
        let _ = DestroyIcon(icon);
    }
}

pub unsafe fn remove(hwnd: HWND) {
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &id(hwnd)) };
}

/// Identificador en el menú del primer personaje; los demás van a continuación.
const FIRST_CHARACTER: usize = 100;

pub enum Choice {
    /// Posición en la lista de personajes.
    Character(usize),
    Autostart,
    Exit,
}

/// Abre el menú junto al ratón. Devuelve `None` si se cierra sin elegir nada.
pub unsafe fn show_menu(
    hwnd: HWND,
    characters: &[Entry],
    current: &str,
    autostart: bool,
) -> Result<Option<Choice>> {
    let check = |on| if on { MF_CHECKED } else { MF_UNCHECKED };
    unsafe {
        let submenu = CreatePopupMenu()?;
        for (index, entry) in characters.iter().enumerate() {
            let flags = MF_STRING | check(entry.id == current);
            let name = HSTRING::from(&entry.name);
            AppendMenuW(submenu, flags, FIRST_CHARACTER + index, &name)?;
        }
        let menu = CreatePopupMenu()?;
        // Al destruir el menú se destruye también el submenú.
        AppendMenuW(menu, MF_POPUP, submenu.0 as usize, w!("Personaje"))?;
        AppendMenuW(
            menu,
            MF_STRING | check(autostart),
            1,
            w!("Arrancar con Windows"),
        )?;
        AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
        AppendMenuW(menu, MF_STRING, 2, w!("Salir"))?;
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        // Windows exige el foco para que el menú se cierre al hacer clic fuera.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
        DestroyMenu(menu)?;
        Ok(match chosen.0 {
            1 => Some(Choice::Autostart),
            2 => Some(Choice::Exit),
            id => (id as usize)
                .checked_sub(FIRST_CHARACTER)
                .map(Choice::Character),
        })
    }
}

fn id(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}
