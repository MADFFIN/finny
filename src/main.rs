// En release no abre una consola; en debug se mantiene para ver mensajes.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod character;
mod config;
mod game;
mod media;
mod music;
mod position;
mod sprite;
mod state;
mod tray;
mod window;

use std::{env, error::Error, fs};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW},
    },
    core::{HSTRING, w},
};

fn main() {
    if let Err(error) = start() {
        show_error(&error.to_string());
    }
}

/// Sin consola, un error por stderr no lo vería nadie.
fn show_error(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Finny"), MB_ICONERROR) };
}

/// Windows borra la marca al terminar el proceso, aunque se cierre a la fuerza.
fn already_running() -> windows::core::Result<bool> {
    unsafe {
        CreateMutexW(None, false, w!("Finny by M4DFFIN"))?;
        Ok(GetLastError() == ERROR_ALREADY_EXISTS)
    }
}

fn start() -> Result<(), Box<dyn Error>> {
    // Vale tanto con `characters` junto al ejecutable como desde `target/` al desarrollar.
    let exe = env::current_exe()?;
    let root = exe
        .ancestors()
        .find(|dir| dir.join("characters").is_dir())
        .ok_or("No encuentro la carpeta «characters».")?;

    let config = config::Config::load(&root.join("finny.toml"))?;
    if env::args().any(|arg| arg == "--diagnose") {
        return Ok(media::diagnose(&config.music, config.games)?);
    }

    if already_running()? {
        return Ok(());
    }

    let dir = root.join("characters/panda");
    let character = character::Character::load(&dir, config.scale)?;
    let icon =
        fs::read(dir.join("icon.png")).map_err(|e| format!("No puedo leer icon.png: {e}"))?;
    // shortcut: se guarda junto a `characters`, pasar a %APPDATA% si hay instalador en Archivos de programa
    window::run(character, config, icon, root.join("position.txt"))?;
    Ok(())
}
