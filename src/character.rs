use crate::{sprite::Sprite, state::State};
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

/// El que sale la primera vez, o si el elegido ya no se puede cargar.
const DEFAULT: &str = "panda";

pub struct Character {
    /// Nombre de su carpeta.
    pub id: &'static str,
    /// `icon.png` tal cual, para la bandeja.
    pub icon: &'static [u8],
    awake: Animation,
    asleep: Animation,
    dancing: Animation,
    watching: Animation,
    gaming: Animation,
    gaming_music: Animation,
}

pub struct Animation {
    pub frames: Vec<Sprite>,
    pub durations_ms: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterFile {
    name: String,
    awake: AnimationFile,
    asleep: AnimationFile,
    dancing: AnimationFile,
    watching: AnimationFile,
    gaming: AnimationFile,
    gaming_music: AnimationFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimationFile {
    image: String,
    durations_ms: Vec<u32>,
}

/// Archivos de un personaje: nombre y contenido.
type Files = &'static [(&'static str, &'static [u8])];

/// Carpetas de `characters`, metidas en el ejecutable por `build.rs`.
const CHARACTERS: &[(&str, Files)] = include!(concat!(env!("OUT_DIR"), "/characters.rs"));

/// Un personaje, sin cargar sus dibujos.
pub struct Entry {
    pub id: &'static str,
    pub name: String,
}

/// Todos los personajes, por orden alfabético.
pub fn list() -> Vec<Entry> {
    let mut entries: Vec<Entry> = CHARACTERS
        .iter()
        .map(|&(id, files)| Entry {
            id,
            // Con un error en el archivo sale igualmente: al elegirlo se verá qué falla.
            name: read_file(files).map_or_else(|_| id.into(), |file| file.name),
        })
        .collect();
    entries.sort_by_key(|entry| entry.name.to_lowercase());
    entries
}

/// Primer fotograma despierto, para enseñarlo en el selector.
pub fn preview(id: &str, scale: usize) -> Option<Sprite> {
    let (_, files) = find(CHARACTERS, id).ok()?;
    let mut awake = Animation::load(files, read_file(files).ok()?.awake, scale).ok()?;
    (!awake.frames.is_empty()).then(|| awake.frames.swap_remove(0))
}

/// Busca por nombre en una lista de personajes o de archivos.
fn find<T: Copy>(list: &[(&'static str, T)], name: &str) -> Result<(&'static str, T), String> {
    let found = list.iter().find(|(other, _)| *other == name);
    found.copied().ok_or_else(|| format!("No existe «{name}»."))
}

fn read_file(files: Files) -> Result<CharacterFile, Box<dyn Error>> {
    let text = str::from_utf8(find(files, "character.toml")?.1)?;
    Ok(toml::from_str(text).map_err(|e| format!("Error en character.toml:\n{e}"))?)
}

impl Character {
    /// Carga el elegido la última vez o, si falla, el de siempre.
    pub fn load_saved(choice: &Path, scale: usize) -> Result<Self, Box<dyn Error>> {
        let id = fs::read_to_string(choice).unwrap_or_default();
        Self::load(id.trim(), scale).or_else(|_| Self::load(DEFAULT, scale))
    }

    pub fn load(id: &str, scale: usize) -> Result<Self, Box<dyn Error>> {
        let (id, files) = find(CHARACTERS, id)?;
        let file = read_file(files)?;
        let character = Self {
            id,
            icon: find(files, "icon.png")?.1,
            awake: Animation::load(files, file.awake, scale)?,
            asleep: Animation::load(files, file.asleep, scale)?,
            dancing: Animation::load(files, file.dancing, scale)?,
            watching: Animation::load(files, file.watching, scale)?,
            gaming: Animation::load(files, file.gaming, scale)?,
            gaming_music: Animation::load(files, file.gaming_music, scale)?,
        };
        let size = |animation: &Animation| {
            let frame = &animation.frames[0];
            (frame.width, frame.height)
        };
        let expected = size(&character.awake);
        let others = [
            &character.asleep,
            &character.dancing,
            &character.watching,
            &character.gaming,
            &character.gaming_music,
        ];
        if others.into_iter().any(|other| size(other) != expected) {
            return Err("Los fotogramas del personaje no miden todos lo mismo.".into());
        }
        Ok(character)
    }

    pub fn animation(&self, state: State) -> &Animation {
        match state {
            State::Awake => &self.awake,
            State::Asleep => &self.asleep,
            State::Dancing => &self.dancing,
            State::Watching => &self.watching,
            State::Gaming => &self.gaming,
            State::GamingWithMusic => &self.gaming_music,
        }
    }
}

impl Animation {
    fn load(files: Files, file: AnimationFile, scale: usize) -> Result<Self, Box<dyn Error>> {
        let (name, png) = find(files, &file.image)?;
        let frames = Sprite::load_strip(png, file.durations_ms.len(), scale)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(Self {
            frames,
            durations_ms: file.durations_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_characters_by_name() {
        let names: Vec<_> = list().into_iter().map(|c| c.name).collect();
        assert!(names.is_sorted());
        assert_eq!((names.len(), names[0].as_str()), (11, "Ajolote"));
    }

    #[test]
    fn loads_every_character() {
        for entry in list() {
            let character = Character::load(entry.id, 2).unwrap();
            assert_eq!(character.id, entry.id);
            for state in [
                State::Awake,
                State::Asleep,
                State::Dancing,
                State::Watching,
                State::Gaming,
                State::GamingWithMusic,
            ] {
                for frame in &character.animation(state).frames {
                    assert_eq!((frame.width, frame.height), (112, 120));
                    assert_eq!(frame.pixels.len(), 112 * 120);
                    assert_eq!(frame.pixels[0], 0, "la esquina debe ser transparente");
                }
            }
        }
    }

    #[test]
    fn remembers_the_choice_or_falls_back_to_the_panda() {
        let file = std::env::temp_dir().join(format!("finny-character-{}.txt", std::process::id()));
        let load = || Character::load_saved(&file, 1).unwrap().id;
        assert_eq!(load(), "panda");
        fs::write(&file, "axolotl\n").unwrap();
        assert_eq!(load(), "axolotl");
        fs::write(&file, "../characters/axolotl").unwrap();
        assert_eq!(load(), "panda");
        fs::remove_file(&file).unwrap();
    }
}
