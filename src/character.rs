use crate::{config::read_toml, sprite::Sprite, state::State};
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

/// El que sale la primera vez, o si el elegido ya no se puede cargar.
const DEFAULT: &str = "panda";

pub struct Character {
    /// Nombre de su carpeta.
    pub id: String,
    /// `icon.png` tal cual, para la bandeja.
    pub icon: Vec<u8>,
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

/// Un personaje de la carpeta `characters`, sin cargar sus dibujos.
pub struct Entry {
    pub id: String,
    pub name: String,
}

/// Personajes instalados, por orden alfabético.
pub fn list(characters: &Path) -> Vec<Entry> {
    let mut entries: Vec<Entry> = fs::read_dir(characters)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|dir| {
            let file = dir.path().join("character.toml");
            let id = dir.file_name().into_string().ok()?;
            // Con un error en el archivo sale igualmente: al elegirlo se verá qué falla.
            file.is_file().then(|| Entry {
                name: read_toml(&file).map_or_else(|_| id.clone(), |file: CharacterFile| file.name),
                id,
            })
        })
        .collect();
    entries.sort_by_key(|entry| entry.name.to_lowercase());
    entries
}

/// Primer fotograma despierto, para enseñarlo en el selector.
pub fn preview(dir: &Path, scale: usize) -> Option<Sprite> {
    let file: CharacterFile = read_toml(&dir.join("character.toml")).ok()?;
    let mut awake = Animation::load(dir, file.awake, scale).ok()?;
    (!awake.frames.is_empty()).then(|| awake.frames.swap_remove(0))
}

impl Character {
    /// Carga el elegido la última vez o, si falla, el de siempre.
    pub fn load_saved(
        characters: &Path,
        choice: &Path,
        scale: usize,
    ) -> Result<Self, Box<dyn Error>> {
        let id = fs::read_to_string(choice).unwrap_or_default();
        if let Some(entry) = list(characters).iter().find(|entry| entry.id == id.trim()) {
            match Self::load(&characters.join(&entry.id), scale) {
                Ok(character) => return Ok(character),
                Err(error) => eprintln!("no se pudo cargar «{}»: {error}", entry.id),
            }
        }
        Self::load(&characters.join(DEFAULT), scale)
    }

    pub fn load(dir: &Path, scale: usize) -> Result<Self, Box<dyn Error>> {
        let file: CharacterFile = read_toml(&dir.join("character.toml"))?;
        let character = Self {
            id: dir.file_name().unwrap_or_default().to_string_lossy().into(),
            icon: fs::read(dir.join("icon.png"))
                .map_err(|e| format!("No puedo leer icon.png: {e}"))?,
            awake: Animation::load(dir, file.awake, scale)?,
            asleep: Animation::load(dir, file.asleep, scale)?,
            dancing: Animation::load(dir, file.dancing, scale)?,
            watching: Animation::load(dir, file.watching, scale)?,
            gaming: Animation::load(dir, file.gaming, scale)?,
            gaming_music: Animation::load(dir, file.gaming_music, scale)?,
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
    fn load(dir: &Path, file: AnimationFile, scale: usize) -> Result<Self, Box<dyn Error>> {
        let image = dir.join(file.image);
        let frames = Sprite::load_strip(&image, file.durations_ms.len(), scale)
            .map_err(|e| format!("{}: {e}", image.display()))?;
        Ok(Self {
            frames,
            durations_ms: file.durations_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn characters() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("characters")
    }

    #[test]
    fn lists_characters_by_name() {
        let names: Vec<_> = list(&characters()).into_iter().map(|c| c.name).collect();
        assert!(names.is_sorted());
        assert_eq!((names.len(), names[0].as_str()), (11, "Ajolote"));
    }

    #[test]
    fn loads_every_character() {
        for entry in list(&characters()) {
            let character = Character::load(&characters().join(&entry.id), 2).unwrap();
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
        let load = || Character::load_saved(&characters(), &file, 1).unwrap().id;
        assert_eq!(load(), "panda");
        fs::write(&file, "axolotl\n").unwrap();
        assert_eq!(load(), "axolotl");
        fs::write(&file, "../characters/axolotl").unwrap();
        assert_eq!(load(), "panda");
        fs::remove_file(&file).unwrap();
    }
}
