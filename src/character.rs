use crate::{
    sprite::Sprite,
    state::{Reaction, State},
};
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
    /// En el orden de `Reaction`.
    reactions: [Animation; 10],
    /// Sacar los audífonos, las palomitas, el mando y el mando con los audífonos puestos.
    transitions: [Animation; 4],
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
    happy: AnimationFile,
    dizzy: AnimationFile,
    dragged: AnimationFile,
    landing: AnimationFile,
    waking: AnimationFile,
    looking: AnimationFile,
    waving: AnimationFile,
    stretching: AnimationFile,
    hopping: AnimationFile,
    eating: AnimationFile,
    headphones: AnimationFile,
    popcorn: AnimationFile,
    controller: AnimationFile,
    controller_music: AnimationFile,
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
    pub fn load_saved(choice: &Path) -> Result<Self, Box<dyn Error>> {
        let id = fs::read_to_string(choice).unwrap_or_default();
        Self::load(id.trim()).or_else(|_| Self::load(DEFAULT))
    }

    /// Los dibujos se guardan sin ampliar, que ocupan mucho menos.
    pub fn load(id: &str) -> Result<Self, Box<dyn Error>> {
        let (id, files) = find(CHARACTERS, id)?;
        let file = read_file(files)?;
        let character = Self {
            id,
            icon: find(files, "icon.png")?.1,
            awake: Animation::load(files, file.awake, 1)?,
            asleep: Animation::load(files, file.asleep, 1)?,
            dancing: Animation::load(files, file.dancing, 1)?,
            watching: Animation::load(files, file.watching, 1)?,
            gaming: Animation::load(files, file.gaming, 1)?,
            gaming_music: Animation::load(files, file.gaming_music, 1)?,
            reactions: [
                Animation::load(files, file.happy, 1)?,
                Animation::load(files, file.dizzy, 1)?,
                Animation::load(files, file.dragged, 1)?,
                Animation::load(files, file.landing, 1)?,
                Animation::load(files, file.waking, 1)?,
                Animation::load(files, file.looking, 1)?,
                Animation::load(files, file.waving, 1)?,
                Animation::load(files, file.stretching, 1)?,
                Animation::load(files, file.hopping, 1)?,
                Animation::load(files, file.eating, 1)?,
            ],
            transitions: [
                Animation::load(files, file.headphones, 1)?,
                Animation::load(files, file.popcorn, 1)?,
                Animation::load(files, file.controller, 1)?,
                Animation::load(files, file.controller_music, 1)?,
            ],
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
        let mut others = others
            .into_iter()
            .chain(&character.reactions)
            .chain(&character.transitions);
        let same = others.all(|other| size(other) == expected);
        drop(others);
        if !same {
            return Err("Los fotogramas del personaje no miden todos lo mismo.".into());
        }
        Ok(character)
    }

    pub fn reaction(&self, reaction: Reaction) -> &Animation {
        &self.reactions[reaction as usize]
    }

    /// Cómo saca lo que usa en `state`; `None` si no usa nada.
    pub fn transition(&self, state: State) -> Option<&Animation> {
        let index = match state {
            State::Awake | State::Asleep => return None,
            State::Dancing => 0,
            State::Watching => 1,
            State::Gaming => 2,
            State::GamingWithMusic => 3,
        };
        Some(&self.transitions[index])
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
    /// Filas transparentes que hay por encima del dibujo.
    pub fn headroom(&self) -> usize {
        let frame = &self.frames[0];
        let first = frame.pixels.iter().position(|&pixel| pixel != 0);
        first.unwrap_or(0) / frame.width
    }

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
            let character = Character::load(entry.id).unwrap();
            assert_eq!(character.id, entry.id);
            let states = [
                State::Awake,
                State::Asleep,
                State::Dancing,
                State::Watching,
                State::Gaming,
                State::GamingWithMusic,
            ];
            let animations = states.map(|state| character.animation(state));
            let others = character.reactions.iter().chain(&character.transitions);
            for animation in animations.into_iter().chain(others) {
                for frame in &animation.frames {
                    assert_eq!((frame.width, frame.height), (56, 68));
                    assert_eq!(frame.pixels.len(), 56 * 68);
                    assert_eq!(frame.pixels[0], 0, "la esquina debe ser transparente");
                }
            }
        }
    }

    #[test]
    fn remembers_the_choice_or_falls_back_to_the_panda() {
        let file = std::env::temp_dir().join(format!("finny-character-{}.txt", std::process::id()));
        let load = || Character::load_saved(&file).unwrap().id;
        assert_eq!(load(), "panda");
        fs::write(&file, "axolotl\n").unwrap();
        assert_eq!(load(), "axolotl");
        fs::write(&file, "../characters/axolotl").unwrap();
        assert_eq!(load(), "panda");
        fs::remove_file(&file).unwrap();
    }
}
