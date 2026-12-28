use crate::{character::Entry, lang::tr, sprite::Sprite};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{BOOL, HSTRING, PCWSTR, Result, w},
};

/// Letras que admite el nombre, para que el saludo no ocupe media pantalla.
pub const MAX_NAME: usize = 24;

// Colores en 0xBBGGRR, como los pide Windows.
const BACKGROUND: COLORREF = COLORREF(0x2E2220);
const TILE: COLORREF = COLORREF(0x43322F);
const TEXT: COLORREF = COLORREF(0xF8FAFA);
const VIOLET: COLORREF = COLORREF(0xEC6284);

/// Que un «&» en el nombre salga tal cual. En el crate está en un módulo que no usamos.
const SS_NOPREFIX: WINDOW_STYLE = WINDOW_STYLE(0x80);

const NAME_FIELD: i32 = 50;
const FIRST_TILE: i32 = 100;

/// Medidas de una casilla, sin escalar.
const TILE_WIDTH: i32 = 136;
const TILE_HEIGHT: i32 = 156;
const GAP: i32 = 8;
const MARGIN: i32 = 16;

struct Field<'a> {
    question: &'a str,
    button: &'a str,
    /// Letras que caben.
    limit: usize,
    text: RefCell<String>,
    font: Cell<HFONT>,
}

struct Picker<'a> {
    heading: &'a str,
    entries: &'a [Entry],
    /// Dibujo de cada personaje; `None` si no se puede cargar.
    previews: &'a [Option<Sprite>],
    current: Option<usize>,
    font: Cell<HFONT>,
}

/// Pregunta el nombre. Devuelve `None` si se cierra sin contestar.
pub unsafe fn ask_name(owner: HWND, current: &str) -> Option<String> {
    let question = tr("¿Cómo quieres que te llame?", "What should I call you?");
    let button = tr("Continuar", "Continue");
    unsafe { ask_text(owner, question, button, MAX_NAME, current) }
}

/// Pregunta el cumpleaños. Devuelve `None` si se cierra sin contestar.
pub unsafe fn ask_birthday(owner: HWND, current: &str) -> Option<String> {
    let question = tr(
        "Día y mes, como 25/12 (vacío para no celebrarlo):",
        "Day and month, like 25/12 (empty to turn it off):",
    );
    unsafe { ask_text(owner, question, tr("Guardar", "Save"), 10, current) }
}

/// Pregunta el canal de Twitch. Devuelve `None` si se cierra sin contestar.
pub unsafe fn ask_channel(owner: HWND, current: &str) -> Option<String> {
    let question = tr(
        "Tu canal de Twitch (vacío para no leer el chat):",
        "Your Twitch channel (empty to stop reading chat):",
    );
    unsafe { ask_text(owner, question, tr("Guardar", "Save"), 80, current) }
}

unsafe fn ask_text(
    owner: HWND,
    question: &str,
    button: &str,
    limit: usize,
    current: &str,
) -> Option<String> {
    let state = Field {
        question,
        button,
        limit,
        text: RefCell::new(current.into()),
        font: Cell::default(),
    };
    let accepted = unsafe { run(owner, &state, Some(field_proc)) } > 0;
    let _ = unsafe { DeleteObject(state.font.get().into()) };
    accepted.then(|| state.text.take())
}

/// Enseña los personajes. Devuelve la posición del elegido, o `None` si se cierra.
pub unsafe fn pick_character(
    owner: HWND,
    heading: &str,
    entries: &[Entry],
    previews: &[Option<Sprite>],
    current: &str,
) -> Option<usize> {
    let state = Picker {
        heading,
        entries,
        previews,
        current: entries.iter().position(|entry| entry.id == current),
        font: Cell::default(),
    };
    let result = unsafe { run(owner, &state, Some(picker_proc)) };
    let _ = unsafe { DeleteObject(state.font.get().into()) };
    usize::try_from(result).ok()?.checked_sub(1)
}

/// Escala entera de los dibujos del selector para la pantalla de `owner`.
pub unsafe fn preview_scale(owner: HWND) -> usize {
    (unsafe { GetDpiForWindow(owner) } as usize * 2 / 96).max(1)
}

/// Abre una ventana vacía y espera a que se cierre; `proc` la llena en `WM_INITDIALOG`.
unsafe fn run<T>(owner: HWND, state: &T, proc: DLGPROC) -> isize {
    #[repr(C, align(4))]
    struct Template {
        header: DLGTEMPLATE,
        /// Sin menú, con la clase normal y sin título.
        rest: [u16; 3],
    }
    let template = Template {
        header: DLGTEMPLATE {
            style: (WS_POPUP | WS_CAPTION | WS_SYSMENU).0,
            ..Default::default()
        },
        rest: [0; 3],
    };
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default().into();
        let state = LPARAM(state as *const T as isize);
        DialogBoxIndirectParamW(Some(instance), &template.header, Some(owner), proc, state)
    }
}

/// Título, tamaño del interior (sin escalar), centrado y tipo de letra.
unsafe fn set_up(hwnd: HWND, title: &str, width: i32, height: i32) -> Result<HFONT> {
    unsafe {
        SetWindowTextW(hwnd, &HSTRING::from(title))?;
        // El 1 es el icono que `build.rs` mete en el .exe. Es compartido: no hay que liberarlo.
        let instance = GetModuleHandleW(None)?.into();
        let size = scaled(hwnd, 16);
        let id = PCWSTR(std::ptr::without_provenance(1));
        if let Ok(icon) = LoadImageW(Some(instance), id, IMAGE_ICON, size, size, LR_SHARED) {
            let small = Some(WPARAM(ICON_SMALL as usize));
            SendMessageW(hwnd, WM_SETICON, small, Some(LPARAM(icon.0 as isize)));
        }
        let dark = BOOL::from(true);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &raw const dark as *const c_void,
            size_of::<BOOL>() as u32,
        );
        let dpi = GetDpiForWindow(hwnd);
        let mut rect = RECT {
            right: scaled(hwnd, width),
            bottom: scaled(hwnd, height),
            ..Default::default()
        };
        let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
        AdjustWindowRectExForDpi(&mut rect, style, false, Default::default(), dpi)?;
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info);
        let area = info.rcWork;
        let x = (area.left + area.right - w) / 2;
        let y = ((area.top + area.bottom - h) / 2).max(area.top);
        SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER)?;

        let mut metrics = NONCLIENTMETRICSW {
            cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            metrics.cbSize,
            Some(&raw mut metrics as *mut c_void),
            0,
            dpi,
        )?;
        metrics.lfMessageFont.lfHeight = -scaled(hwnd, 15);
        Ok(CreateFontIndirectW(&metrics.lfMessageFont))
    }
}

unsafe fn scaled(hwnd: HWND, value: i32) -> i32 {
    value * unsafe { GetDpiForWindow(hwnd) } as i32 / 96
}

/// Añade un control; `area` es x, y, ancho y alto sin escalar.
unsafe fn add(
    hwnd: HWND,
    class: PCWSTR,
    text: &str,
    style: WINDOW_STYLE,
    area: [i32; 4],
    id: i32,
    font: HFONT,
) -> Result<HWND> {
    unsafe {
        let [x, y, w, h] = area.map(|value| scaled(hwnd, value));
        let control = CreateWindowExW(
            Default::default(),
            class,
            &HSTRING::from(text),
            WS_CHILD | WS_VISIBLE | style,
            x,
            y,
            w,
            h,
            Some(hwnd),
            Some(HMENU(id as isize as *mut c_void)),
            None,
            None,
        )?;
        SendMessageW(control, WM_SETFONT, Some(WPARAM(font.0 as usize)), None);
        Ok(control)
    }
}

const BUTTON: WINDOW_STYLE = WINDOW_STYLE(WS_TABSTOP.0 | BS_OWNERDRAW as u32);

unsafe extern "system" fn field_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, lparam.0);
        }
        let Some(state) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Field).as_ref() else {
            return 0;
        };
        match msg {
            WM_INITDIALOG => {
                let build = || -> Result<()> {
                    let font = set_up(hwnd, "Finny", 400, 136)?;
                    state.font.set(font);
                    add(
                        hwnd,
                        w!("STATIC"),
                        state.question,
                        Default::default(),
                        [16, 16, 368, 24],
                        0,
                        font,
                    )?;
                    let style = WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
                    let text = state.text.borrow();
                    let field = add(
                        hwnd,
                        w!("EDIT"),
                        &text,
                        style,
                        [16, 46, 368, 26],
                        NAME_FIELD,
                        font,
                    )?;
                    SendMessageW(field, EM_LIMITTEXT, Some(WPARAM(state.limit)), None);
                    SendMessageW(field, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                    add(
                        hwnd,
                        w!("BUTTON"),
                        state.button,
                        BUTTON,
                        [274, 88, 110, 32],
                        IDOK.0,
                        font,
                    )?;
                    // Da error si antes no había foco en ninguna ventana de Finny, y no lo es.
                    let _ = SetFocus(Some(field));
                    Ok(())
                };
                if let Err(error) = build() {
                    eprintln!("no se pudo abrir la ventana: {error}");
                    let _ = EndDialog(hwnd, 0);
                }
                0
            }
            WM_COMMAND if wparam.0 as i32 == IDOK.0 => {
                let mut text = vec![0; state.limit + 1];
                let field = GetDlgItem(Some(hwnd), NAME_FIELD).unwrap_or_default();
                let length = GetWindowTextW(field, &mut text) as usize;
                state
                    .text
                    .replace(String::from_utf16_lossy(&text[..length]).trim().into());
                let _ = EndDialog(hwnd, 1);
                1
            }
            WM_DRAWITEM => {
                let item = &*(lparam.0 as *const DRAWITEMSTRUCT);
                fill(item.hDC, item.rcItem, VIOLET);
                if item.itemState.0 & ODS_FOCUS.0 != 0 {
                    frame(item.hDC, item.rcItem, TEXT, scaled(hwnd, 2));
                }
                label(item.hDC, item.rcItem, state.button);
                1
            }
            _ => common(hwnd, msg, wparam),
        }
    }
}

/// Columnas de la cuadrícula: con muchos personajes crece a lo ancho.
// shortcut: sin barra de desplazamiento, añadirla si algún día pasan de unos 30
fn columns(count: usize) -> usize {
    count.div_ceil(3).max(4)
}

unsafe extern "system" fn picker_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, lparam.0);
        }
        let Some(state) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Picker).as_ref() else {
            return 0;
        };
        match msg {
            WM_INITDIALOG => {
                let build = || -> Result<()> {
                    let columns = columns(state.entries.len());
                    let rows = state.entries.len().div_ceil(columns) as i32;
                    let width = 2 * MARGIN + columns as i32 * (TILE_WIDTH + GAP) - GAP;
                    let top = MARGIN + 32;
                    let height = top + rows * (TILE_HEIGHT + GAP) - GAP + MARGIN;
                    let title = tr("Elige tu mascota", "Choose your pet");
                    let font = set_up(hwnd, title, width, height)?;
                    state.font.set(font);
                    let area = [MARGIN, MARGIN, width - 2 * MARGIN, 24];
                    add(
                        hwnd,
                        w!("STATIC"),
                        state.heading,
                        SS_NOPREFIX,
                        area,
                        0,
                        font,
                    )?;
                    for (index, entry) in state.entries.iter().enumerate() {
                        let x = MARGIN + (index % columns) as i32 * (TILE_WIDTH + GAP);
                        let y = top + (index / columns) as i32 * (TILE_HEIGHT + GAP);
                        let area = [x, y, TILE_WIDTH, TILE_HEIGHT];
                        let id = FIRST_TILE + index as i32;
                        let tile = add(hwnd, w!("BUTTON"), &entry.name, BUTTON, area, id, font)?;
                        if index == state.current.unwrap_or(0) {
                            // Da error si antes no había foco en ninguna ventana de Finny, y no lo es.
                            let _ = SetFocus(Some(tile));
                        }
                    }
                    Ok(())
                };
                if let Err(error) = build() {
                    eprintln!("no se pudo abrir la ventana: {error}");
                    let _ = EndDialog(hwnd, 0);
                }
                0
            }
            WM_COMMAND if wparam.0 as i32 != IDCANCEL.0 => {
                // Con Intro llega `IDOK`: vale la casilla que tenga el foco.
                let id = if wparam.0 as i32 == IDOK.0 {
                    GetDlgCtrlID(GetFocus())
                } else {
                    wparam.0 as i32 // también lleva el aviso: solo coincide si es un clic
                };
                let tile = id - FIRST_TILE;
                if (0..state.entries.len() as i32).contains(&tile) {
                    let _ = EndDialog(hwnd, tile as isize + 1);
                }
                1
            }
            WM_DRAWITEM => {
                let item = &*(lparam.0 as *const DRAWITEMSTRUCT);
                let index = (item.CtlID as i32 - FIRST_TILE) as usize;
                if let Some(entry) = state.entries.get(index) {
                    let current = state.current == Some(index);
                    let focus = item.itemState.0 & ODS_FOCUS.0 != 0;
                    draw_tile(
                        hwnd,
                        item,
                        &entry.name,
                        state.previews[index].as_ref(),
                        current,
                        focus,
                    );
                }
                1
            }
            _ => common(hwnd, msg, wparam),
        }
    }
}

unsafe fn draw_tile(
    hwnd: HWND,
    item: &DRAWITEMSTRUCT,
    name: &str,
    preview: Option<&Sprite>,
    current: bool,
    focus: bool,
) {
    unsafe {
        let (dc, area) = (item.hDC, item.rcItem);
        fill(dc, area, if current { VIOLET } else { TILE });
        if focus {
            frame(dc, area, TEXT, scaled(hwnd, 2));
        }
        let name_top = area.bottom - scaled(hwnd, 30);
        if let Some(sprite) = preview {
            let (w, h) = (sprite.width as i32, sprite.height as i32);
            let x = area.left + (area.right - area.left - w) / 2;
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
                ..Default::default()
            };
            let _ = sprite.with_dc(|source| {
                GdiAlphaBlend(dc, x, name_top - h, w, h, source, 0, 0, w, h, blend).ok()
            });
        }
        label(
            dc,
            RECT {
                top: name_top,
                ..area
            },
            name,
        );
    }
}

/// Colores y cierre, iguales en las dos ventanas.
unsafe fn common(hwnd: HWND, msg: u32, wparam: WPARAM) -> isize {
    unsafe {
        match msg {
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
                let color = if msg == WM_CTLCOLOREDIT {
                    TILE
                } else {
                    BACKGROUND
                };
                let dc = HDC(wparam.0 as *mut c_void);
                SetTextColor(dc, TEXT);
                SetBkColor(dc, color);
                SetDCBrushColor(dc, color);
                GetStockObject(DC_BRUSH).0 as isize
            }
            // La X y Escape.
            WM_COMMAND if wparam.0 as i32 == IDCANCEL.0 => {
                let _ = EndDialog(hwnd, 0);
                1
            }
            _ => 0,
        }
    }
}

unsafe fn fill(dc: HDC, area: RECT, color: COLORREF) {
    unsafe {
        SetDCBrushColor(dc, color);
        FillRect(dc, &area, HBRUSH(GetStockObject(DC_BRUSH).0));
    }
}

unsafe fn frame(dc: HDC, mut area: RECT, color: COLORREF, thickness: i32) {
    unsafe {
        SetDCBrushColor(dc, color);
        for _ in 0..thickness {
            FrameRect(dc, &area, HBRUSH(GetStockObject(DC_BRUSH).0));
            let _ = InflateRect(&mut area, -1, -1);
        }
    }
}

unsafe fn label(dc: HDC, mut area: RECT, text: &str) {
    unsafe {
        SetTextColor(dc, TEXT);
        SetBkMode(dc, TRANSPARENT);
        let mut text: Vec<u16> = text.encode_utf16().collect();
        let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
        DrawTextW(dc, &mut text, &mut area, format);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_keeps_three_rows_at_most() {
        for (count, expected) in [(1, 4), (11, 4), (12, 4), (13, 5), (20, 7), (30, 10)] {
            assert_eq!(columns(count), expected);
            assert!(count.div_ceil(columns(count)) <= 3);
        }
    }
}
