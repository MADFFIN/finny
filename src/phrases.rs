use crate::lang::tr;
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
    Petted,
}

/// Lo mínimo entre dos frases que no responden a un clic.
const GAP: Duration = Duration::from_secs(10 * 60);

/// Tiempo de uso para sugerir un descanso, y entre un aviso de madrugada y otro.
pub const LONG_USE: Duration = Duration::from_secs(2 * 60 * 60);

impl Moment {
    /// Responde a un clic: no cuenta para la pausa entre frases.
    pub fn is_answer(self) -> bool {
        matches!(self, Self::Click | Self::Dizzy | Self::Petted)
    }

    /// Si toca hablar. `since` es el tiempo desde la última frase; `None` si no ha dicho ninguna.
    pub fn speaks(self, since: Option<Duration>, random: u64) -> bool {
        match self {
            Self::Click => random.is_multiple_of(3),
            Self::Dizzy | Self::Petted => random.is_multiple_of(2),
            _ => since.is_none_or(|since| since >= GAP),
        }
    }

    /// Una frase al azar; `character` es la carpeta de la mascota.
    pub fn phrase(self, character: &str, random: u64) -> &'static str {
        let food = match character {
            "panda" => ("¡Bambú!", "Bamboo!"),
            "axolotl" => ("¡Gambita!", "Shrimp!"),
            "capybara" => ("¡Sandía!", "Watermelon!"),
            "fox" => ("¡Muslito!", "Drumstick!"),
            "raccoon" => ("¡Galleta!", "Cookie!"),
            cat if cat.starts_with("cat_") => ("¡Pescadito!", "Fishy!"),
            dog if dog.starts_with("dog_") => ("¡Huesito!", "Bone!"),
            _ => ("¡Qué rico!", "Yummy!"),
        };
        let phrases: &[(&'static str, &'static str)] = match self {
            Self::Music => &[
                ("¡Qué temazo!", "What a tune!"),
                ("¡A bailar!", "Let's dance!"),
                ("¡Súbelo!", "Turn it up!"),
                ("¡Esta me gusta!", "I love this one!"),
                ("¡Dale ritmo!", "Feel the beat!"),
            ],
            Self::Video => &[
                ("¿Me haces sitio?", "Make some room?"),
                ("¡Palomitas listas!", "Popcorn's ready!"),
                ("¿Qué vemos hoy?", "What are we watching?"),
                ("¡Silencio, que empieza!", "Shh, it's starting!"),
            ],
            Self::Waking => &[
                ("¡Has vuelto!", "You're back!"),
                ("Cinco minutitos más…", "Five more minutes…"),
                ("Soñaba contigo", "I dreamt about you"),
                ("¿Me he dormido?", "Did I fall asleep?"),
            ],
            Self::Eating => &[
                ("¡Ñam!", "Nom!"),
                ("¡Qué hambre!", "I'm so hungry!"),
                ("¿Quieres un poco?", "Want some?"),
                food,
                food,
            ],
            Self::Rest => &[
                ("Llevas 2 horas, ¿descansas?", "2 hours already. Break?"),
                ("¿Estiramos las patas?", "Shall we stretch?"),
                ("¿Un vasito de agua?", "A glass of water?"),
            ],
            Self::Late => &[
                ("¿No tienes sueño?", "Aren't you sleepy?"),
                ("Es tardísimo…", "It's so late…"),
                ("¿Nos vamos a dormir?", "Bedtime?"),
            ],
            Self::Click => &[
                ("¡Jeje!", "Hehe!"),
                ("¡Otra vez!", "Again!"),
                ("¡Hola!", "Hi!"),
                ("¡Cosquillas!", "That tickles!"),
                ("¡Aquí estoy!", "Here I am!"),
            ],
            Self::Petted => &[
                ("¡Qué gustito!", "That feels nice!"),
                ("Más, más…", "More, more…"),
                ("Ahí, ahí…", "Right there…"),
                ("¡Mimos!", "Cuddles!"),
            ],
            Self::Dizzy => &[
                ("Todo da vueltas…", "Everything is spinning…"),
                ("¡Para, para!", "Stop, stop!"),
                ("Veo estrellitas…", "I see stars…"),
            ],
        };
        // Los bits altos: con los bajos se decide si habla.
        let (spanish, english) = phrases[(random >> 32) as usize % phrases.len()];
        tr(spanish, english)
    }
}

/// Saludo al abrirse, según la hora. En una fiesta usa el suyo, `party`.
pub fn greeting(hour: u16, name: &str, party: Option<&str>, random: u64) -> String {
    let hello = match hour {
        _ if let Some(hello) = party => hello,
        _ if random.is_multiple_of(3) => tr("¡Hola", "Hi"),
        6..12 => tr("¡Buenos días", "Good morning"),
        12..20 => tr("¡Buenas tardes", "Good afternoon"),
        _ => tr("¡Buenas noches", "Good evening"),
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
