// En release no abre una consola; en debug se mantiene para ver mensajes.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
    Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW},
    core::{HSTRING, w},
};

fn main() {
    if let Err(error) = start() {
        // Sin consola, un error por stderr no lo vería nadie.
        let text = HSTRING::from(error.to_string());
        unsafe { MessageBoxW(None, &text, w!("Finny"), MB_ICONERROR) };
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

    let dir = root.join("characters/panda");
    let character = character::Character::load(&dir, config.scale)?;
    let icon =
        fs::read(dir.join("icon.png")).map_err(|e| format!("No puedo leer icon.png: {e}"))?;
    // shortcut: se guarda junto a `characters`, pasar a %APPDATA% si hay instalador en Archivos de programa
    window::run(character, config, icon, root.join("position.txt"))?;
    Ok(())
}
