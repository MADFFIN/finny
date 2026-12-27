use crate::{game, lang::tr, music};
use serde::{Deserialize, de::DeserializeOwned};
use std::{error::Error, fs, path::Path, time::Duration};

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub scale: usize,
    sleep_after_minutes: f64,
    pub music: music::Rules,
    pub games: game::Rules,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scale: 2,
            sleep_after_minutes: 5.0,
            music: music::Rules::default(),
            games: game::Rules::default(),
        }
    }
}

impl Config {
    /// Si el archivo no existe, usa los valores por defecto.
    pub fn load(file: &Path) -> Result<Self, Box<dyn Error>> {
        let config = if file.exists() {
            read_toml(file)?
        } else {
            Self::default()
        };
        config
            .validate()
            .map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !(1..=16).contains(&self.scale) {
            return Err(tr(
                "«scale» debe estar entre 1 y 16.",
                "“scale” must be between 1 and 16.",
            ));
        }
        // Un día como máximo; también descarta `nan`, `inf` y negativos.
        if !(self.sleep_after_minutes > 0.0 && self.sleep_after_minutes <= 1440.0) {
            return Err(tr(
                "«sleep_after_minutes» debe ser mayor que 0 y como mucho 1440.",
                "“sleep_after_minutes” must be above 0 and at most 1440.",
            ));
        }
        self.music.validate()
    }

    pub fn sleep_after(&self) -> Duration {
        Duration::from_secs_f64(self.sleep_after_minutes * 60.0)
    }
}

fn read_toml<T: DeserializeOwned>(file: &Path) -> Result<T, Box<dyn Error>> {
    let text = fs::read_to_string(file).map_err(|e| {
        format!(
            "{} {}: {e}",
            tr("No puedo leer", "I can't read"),
            file.display()
        )
    })?;
    Ok(toml::from_str(&text)
        .map_err(|e| format!("{} {}:\n{e}", tr("Error en", "Error in"), file.display()))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_is_valid() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("finny.toml");
        assert!(file.exists());
        Config::load(&file).unwrap();
    }

    #[test]
    fn missing_values_use_the_defaults() {
        let config: Config = toml::from_str("sleep_after_minutes = 0.5").unwrap();
        assert_eq!(config.scale, 2);
        assert_eq!(config.sleep_after(), Duration::from_secs(30));
    }

    #[test]
    fn rejects_values_out_of_range_and_typos() {
        for text in [
            "scale = 0",
            "scale = 17",
            "sleep_after_minutes = 0",
            "sleep_after_minutes = -1",
            "sleep_after_minutes = nan",
            "sleep_after_minutes = inf",
        ] {
            let config: Config = toml::from_str(text).unwrap();
            assert!(config.validate().is_err(), "{text}");
        }
        assert!(toml::from_str::<Config>("scal = 4").is_err());
    }
}
