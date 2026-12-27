use windows::{
    Win32::{Foundation::*, UI::Shell::*, UI::WindowsAndMessaging::*},
    core::{Result, w},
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

pub enum Choice {
    Character,
    Name,
    Twitch,
    Costumes,
    Autostart,
    Updates,
    Exit,
}

/// Lo que está activado en el menú.
pub struct Options {
    /// Está leyendo un chat.
    pub twitch: bool,
    /// Se disfraza en las fiestas.
    pub costumes: bool,
    pub autostart: bool,
    /// `None` si esta copia no se actualiza sola: no sale en el menú.
    pub updates: Option<bool>,
}

/// Abre el menú junto al ratón. Devuelve `None` si se cierra sin elegir nada.
pub unsafe fn show_menu(hwnd: HWND, options: Options) -> Result<Option<Choice>> {
    unsafe {
        let menu = CreatePopupMenu()?;
        let check = |on| MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED };
        AppendMenuW(menu, MF_STRING, 1, w!("Elegir mascota…"))?;
        AppendMenuW(menu, MF_STRING, 2, w!("Cambiar nombre…"))?;
        AppendMenuW(menu, check(options.twitch), 6, w!("Chat de Twitch…"))?;
        AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
        let costumes = check(options.costumes);
        AppendMenuW(menu, costumes, 7, w!("Disfrazarse en las fiestas"))?;
        let autostart = check(options.autostart);
        AppendMenuW(menu, autostart, 3, w!("Arrancar con Windows"))?;
        if let Some(updates) = options.updates {
            AppendMenuW(menu, check(updates), 4, w!("Actualizar automáticamente"))?;
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
        AppendMenuW(menu, MF_STRING, 5, w!("Salir"))?;
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        // Windows exige el foco para que el menú se cierre al hacer clic fuera.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
        DestroyMenu(menu)?;
        Ok(match chosen.0 {
            1 => Some(Choice::Character),
            2 => Some(Choice::Name),
            3 => Some(Choice::Autostart),
            4 => Some(Choice::Updates),
            5 => Some(Choice::Exit),
            6 => Some(Choice::Twitch),
            7 => Some(Choice::Costumes),
            _ => None,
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
