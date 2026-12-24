use crate::{config::read_toml, sprite::Sprite, state::State};
use serde::Deserialize;
use std::{error::Error, path::Path};

pub struct Character {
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

impl Character {
    pub fn load(dir: &Path, scale: usize) -> Result<Self, Box<dyn Error>> {
        let file: CharacterFile = read_toml(&dir.join("character.toml"))?;
        let character = Self {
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

    #[test]
    fn loads_the_panda() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("characters/panda");
        let panda = Character::load(&dir, 2).unwrap();
        for state in [
            State::Awake,
            State::Asleep,
            State::Dancing,
            State::Watching,
            State::Gaming,
            State::GamingWithMusic,
        ] {
            for frame in &panda.animation(state).frames {
                assert_eq!((frame.width, frame.height), (112, 120));
                assert_eq!(frame.pixels.len(), 112 * 120);
                assert_eq!(frame.pixels[0], 0, "la esquina debe ser transparente");
            }
        }
    }
}
