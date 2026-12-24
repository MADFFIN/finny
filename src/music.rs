use serde::Deserialize;

/// Lo que Windows cuenta de algo que está sonando.
pub struct Track {
    pub app_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
}

/// Listas para reconocer música cuando no llega el álbum. No distinguen mayúsculas.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    channels: Vec<String>,
    title_words: Vec<String>,
    not_music_words: Vec<String>,
}

impl Default for Rules {
    fn default() -> Self {
        let list = |words: &[&str]| words.iter().map(|word| word.to_string()).collect();
        Self {
            channels: vec![],
            title_words: list(&[
                "official music video",
                "official video",
                "official audio",
                "official lyric",
                "lyric video",
                "lyrics",
                "video oficial",
                "audio oficial",
                "videoclip",
                "con letra",
                "visualizer",
            ]),
            not_music_words: list(&["reaction", "reacción", "reacciona", "tutorial"]),
        }
    }
}

impl Rules {
    pub fn validate(&self) -> Result<(), &'static str> {
        // Un texto vacío está dentro de cualquier título y lo aceptaría o descartaría todo.
        let mut words = [&self.channels, &self.title_words, &self.not_music_words]
            .into_iter()
            .flatten();
        if words.any(|word| word.trim().is_empty()) {
            return Err("las listas de [music] no pueden tener textos vacíos.");
        }
        Ok(())
    }

    /// Prudente: ante la duda, no es música.
    pub fn is_music(&self, track: &Track) -> bool {
        // «Spotify.exe» en la versión de escritorio y «SpotifyAB.SpotifyMusic_...» en la de la Store.
        if track.app_id.to_lowercase().starts_with("spotify") || !track.album.trim().is_empty() {
            return true;
        }
        let title = track.title.to_lowercase();
        let has_any = |words: &[String]| words.iter().any(|w| title.contains(&w.to_lowercase()));
        !has_any(&self.not_music_words)
            && (self.is_music_channel(&track.artist) || has_any(&self.title_words))
    }

    fn is_music_channel(&self, artist: &str) -> bool {
        let artist = artist.trim().to_lowercase();
        // YouTube crea canales «Artista - Topic», que en español se llaman «Artista - Tema».
        artist.ends_with(" - topic")
            || artist.ends_with(" - tema")
            || artist.contains("vevo")
            || self
                .channels
                .iter()
                .any(|c| c.trim().to_lowercase() == artist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_music(app_id: &str, title: &str, artist: &str, album: &str) -> bool {
        let [app_id, title, artist, album] = [app_id, title, artist, album].map(String::from);
        Rules::default().is_music(&Track {
            app_id,
            title,
            artist,
            album,
        })
    }

    #[test]
    fn real_data_from_chrome() {
        let official = "Tiësto & Karol G - Don't Be Shy (Official Music Video)";
        assert!(is_music("Chrome", official, "Tiësto", ""));
        let artist = "Fuerza Regida y Grupo Frontera";
        assert!(is_music("Chrome", "COQUETA", artist, "MALA MÍA"));
        assert!(!is_music("Chrome", "[YTPH} El Crinch", "De Tó un Poop", ""));
    }

    #[test]
    fn spotify_is_always_music() {
        assert!(is_music("Spotify.exe", "", "", ""));
        let store = "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify";
        assert!(is_music(store, "", "", ""));
    }

    #[test]
    fn music_channels() {
        assert!(is_music("Chrome", "Canción", "Artista - Topic", ""));
        assert!(is_music("Chrome", "Canción", "Artista - Tema", ""));
        assert!(is_music("Chrome", "Canción", "TiestoVEVO", ""));
        assert!(!is_music("Chrome", "Canción", "Artista", ""));
    }

    #[test]
    fn talking_about_music_is_not_music() {
        let title = "REACCIÓN a Don't Be Shy (Official Music Video)";
        assert!(!is_music("Chrome", title, "Alguien", ""));
    }

    #[test]
    fn channels_added_by_the_user() {
        let rules: Rules = toml::from_str("channels = ['Mi Grupo']").unwrap();
        let track = |artist: &str| Track {
            app_id: "Chrome".into(),
            title: "Mi Grupo - Canción".into(),
            artist: artist.into(),
            album: String::new(),
        };
        assert!(rules.is_music(&track("mi grupo")));
        assert!(!rules.is_music(&track("Mi Grupo Fans")));
    }

    #[test]
    fn rejects_empty_words() {
        let rules: Rules = toml::from_str("title_words = ['']").unwrap();
        assert!(rules.validate().is_err());
    }
}
