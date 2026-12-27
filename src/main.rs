// En release no abre una consola; en debug se mantiene para ver mensajes.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod bubble;
mod character;
mod config;
mod dialogs;
mod game;
mod lang;
mod media;
mod music;
mod package;
mod party;
mod phrases;
mod position;
mod registry;
mod sprite;
mod state;
mod tray;
mod twitch;
mod update;
mod walk;
mod window;

use std::{env, error::Error};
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
    // Vale tanto con `finny.toml` junto al ejecutable como desde `target/` al desarrollar.
    let exe = env::current_exe()?;
    let root = exe
        .ancestors()
        .skip(1)
        .find(|dir| dir.join("finny.toml").is_file())
        .or(exe.parent())
        .ok_or("No encuentro la carpeta de Finny. / Finny's folder is missing.")?;

    let private = if package::is_packaged() {
        Some(package::folder(root)?)
    } else {
        None
    };
    let root = private.as_deref().unwrap_or(root);

    lang::load(&root.join("language.txt"), &root.join("name.txt"));
    let config = config::Config::load(&root.join("finny.toml"))?;
    if env::args().any(|arg| arg == "--diagnose") {
        return Ok(media::diagnose(
            &config.music,
            game::Detector::new(config.games),
        )?);
    }

    if already_running()? {
        return Ok(());
    }

    window::run(config, root)?;
    Ok(())
}
