use std::time::Duration;

/// Cuándo dice algo en la nube.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Music,
    Video,
    Waking,
    Eating,
    /// Mucho rato seguido delante del PC.
    Rest,
    /// Despierto de madrugada.
    Late,
    Click,
    Dizzy,
}

/// Lo mínimo entre dos frases que no responden a un clic.
const GAP: Duration = Duration::from_secs(10 * 60);

/// Tiempo de uso para sugerir un descanso, y entre un aviso de madrugada y otro.
pub const LONG_USE: Duration = Duration::from_secs(2 * 60 * 60);

impl Moment {
    /// Responde a un clic: no cuenta para la pausa entre frases.
    pub fn is_answer(self) -> bool {
        matches!(self, Self::Click | Self::Dizzy)
    }

    /// Si toca hablar. `since` es el tiempo desde la última frase; `None` si no ha dicho ninguna.
    pub fn speaks(self, since: Option<Duration>, random: u64) -> bool {
        match self {
            Self::Click => random.is_multiple_of(3),
            Self::Dizzy => random.is_multiple_of(2),
            _ => since.is_none_or(|since| since >= GAP),
        }
    }

    /// Una frase al azar; `character` es la carpeta de la mascota.
    pub fn phrase(self, character: &str, random: u64) -> &'static str {
        let food = match character {
            "panda" => "¡Bambú!",
            "axolotl" => "¡Gambita!",
            "capybara" => "¡Sandía!",
            "fox" => "¡Muslito!",
            "raccoon" => "¡Galleta!",
            cat if cat.starts_with("cat_") => "¡Pescadito!",
            _ => "¡Qué rico!",
        };
        let phrases: &[&'static str] = match self {
            Self::Music => &[
                "¡Qué temazo!",
                "¡A bailar!",
                "¡Súbelo!",
                "¡Esta me gusta!",
                "¡Dale ritmo!",
            ],
            Self::Video => &[
                "¿Me haces sitio?",
                "¡Palomitas listas!",
                "¿Qué vemos hoy?",
                "¡Silencio, que empieza!",
            ],
            Self::Waking => &[
                "¡Has vuelto!",
                "Cinco minutitos más…",
                "Soñaba contigo",
                "¿Me he dormido?",
            ],
            Self::Eating => &["¡Ñam!", "¡Qué hambre!", "¿Quieres un poco?", food, food],
            Self::Rest => &[
                "Llevas 2 horas, ¿descansas?",
                "¿Estiramos las patas?",
                "¿Un vasito de agua?",
            ],
            Self::Late => &["¿No tienes sueño?", "Es tardísimo…", "¿Nos vamos a dormir?"],
            Self::Click => &[
                "¡Jeje!",
                "¡Otra vez!",
                "¡Hola!",
                "¡Cosquillas!",
                "¡Aquí estoy!",
            ],
            Self::Dizzy => &["Todo da vueltas…", "¡Para, para!", "Veo estrellitas…"],
        };
        // Los bits altos: con los bajos se decide si habla.
        phrases[(random >> 32) as usize % phrases.len()]
    }
}

/// Saludo al abrirse, según la hora. En una fiesta usa el suyo, `party`.
pub fn greeting(hour: u16, name: &str, party: Option<&str>, random: u64) -> String {
    let hello = match hour {
        _ if let Some(hello) = party => hello,
        _ if random.is_multiple_of(3) => "¡Hola",
        6..12 => "¡Buenos días",
        12..20 => "¡Buenas tardes",
        _ => "¡Buenas noches",
    };
    if name.is_empty() {
        format!("{hello}!")
    } else {
        format!("{hello}, {name}!")
    }
}

/// De 1 a 5 de la madrugada.
pub fn is_late(hour: u16) -> bool {
    (1..6).contains(&hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_between_phrases_but_answers_clicks() {
        let minutes = |n: u64| Some(Duration::from_secs(60 * n));
        assert!(Moment::Music.speaks(None, 1));
        assert!(!Moment::Music.speaks(minutes(9), 0));
        assert!(Moment::Music.speaks(minutes(10), 1));
        assert!(Moment::Click.speaks(minutes(0), 3));
        assert!(!Moment::Click.speaks(minutes(60), 4));
    }

    #[test]
    fn every_character_has_its_food() {
        for entry in crate::character::list() {
            let said = |n: u64| Moment::Eating.phrase(entry.id, n << 32);
            assert_ne!(said(3), "¡Qué rico!", "{}", entry.id);
        }
    }

    #[test]
    fn greets_by_the_hour() {
        assert_eq!(greeting(8, "Ana", None, 1), "¡Buenos días, Ana!");
        assert_eq!(greeting(15, "", None, 1), "¡Buenas tardes!");
        assert_eq!(greeting(23, "Ana", None, 1), "¡Buenas noches, Ana!");
        assert_eq!(greeting(2, "Ana", None, 1), "¡Buenas noches, Ana!");
        assert_eq!(greeting(8, "Ana", None, 3), "¡Hola, Ana!");
        let party = Some("¡Feliz año nuevo");
        assert_eq!(greeting(8, "Ana", party, 3), "¡Feliz año nuevo, Ana!");
    }
}
