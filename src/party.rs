//! Disfraces por fechas. Los dibujos salen de `tools/draw/parties.py`.
use crate::{lang::tr, sprite::Sprite};
use When::{Days, HolyWeek};
use std::error::Error;

/// Filas que tienen los dibujos de las fiestas por encima del fotograma del personaje.
const ABOVE: usize = 22;

/// Un texto en español y en inglés.
type Both = (&'static str, &'static str);

/// Unos días del año con su disfraz.
#[derive(Debug, PartialEq)]
pub struct Party {
    when: When,
    hello: Both,
    phrases: &'static [Both],
    art: Art,
}

#[derive(Debug, PartialEq)]
enum When {
    /// Del primero al último, en mes y día.
    Days((u16, u16), (u16, u16)),
    /// Del lunes al Domingo de Pascua, que cambia cada año.
    HolyWeek,
}

#[derive(Debug, PartialEq)]
struct Art {
    hat: &'static [u8],
    small_hat: &'static [u8],
    effect: &'static [u8],
}

const NEW_YEAR: Art = Art {
    hat: include_bytes!("../parties/new_year/hat.png"),
    small_hat: include_bytes!("../parties/new_year/small_hat.png"),
    effect: include_bytes!("../parties/new_year/effect.png"),
};

const VALENTINE: Art = Art {
    hat: include_bytes!("../parties/valentine/hat.png"),
    small_hat: include_bytes!("../parties/valentine/small_hat.png"),
    effect: include_bytes!("../parties/valentine/effect.png"),
};

const EASTER: Art = Art {
    hat: include_bytes!("../parties/easter/hat.png"),
    small_hat: include_bytes!("../parties/easter/small_hat.png"),
    effect: include_bytes!("../parties/easter/effect.png"),
};

const HALLOWEEN: Art = Art {
    hat: include_bytes!("../parties/halloween/hat.png"),
    small_hat: include_bytes!("../parties/halloween/small_hat.png"),
    effect: include_bytes!("../parties/halloween/effect.png"),
};

const DAY_OF_THE_DEAD: Art = Art {
    hat: include_bytes!("../parties/day_of_the_dead/hat.png"),
    small_hat: include_bytes!("../parties/day_of_the_dead/small_hat.png"),
    effect: include_bytes!("../parties/day_of_the_dead/effect.png"),
};

const CHRISTMAS: Art = Art {
    hat: include_bytes!("../parties/christmas/hat.png"),
    small_hat: include_bytes!("../parties/christmas/small_hat.png"),
    effect: include_bytes!("../parties/christmas/effect.png"),
};

static PARTIES: &[Party] = &[
    Party {
        when: Days((12, 30), (12, 31)),
        hello: ("¡Felices fiestas", "Happy holidays"),
        phrases: &[
            ("¡Ya casi es año nuevo!", "It's almost New Year!"),
            ("¿Listo para la cuenta atrás?", "Ready for the countdown?"),
            ("¡Qué año, eh!", "What a year, huh!"),
        ],
        art: NEW_YEAR,
    },
    Party {
        when: Days((1, 1), (1, 2)),
        hello: ("¡Feliz año nuevo", "Happy New Year"),
        phrases: &[
            ("¡Feliz año nuevo!", "Happy New Year!"),
            ("¡A estrenar el año!", "Brand new year!"),
            ("¿Ya tienes propósitos?", "Any resolutions?"),
        ],
        art: NEW_YEAR,
    },
    Party {
        when: Days((2, 10), (2, 14)),
        hello: ("¡Feliz San Valentín", "Happy Valentine's Day"),
        phrases: &[
            ("¡Te quiero!", "I love you!"),
            ("¡Un abrazo!", "Hugs!"),
            ("¿Eres mi Valentín?", "Be my Valentine?"),
        ],
        art: VALENTINE,
    },
    Party {
        when: HolyWeek,
        hello: ("¡Felices Pascuas", "Happy Easter"),
        phrases: &[
            ("¡Encontré un huevo!", "I found an egg!"),
            ("¿Dónde está el chocolate?", "Where's the chocolate?"),
            ("¡Soy un conejito!", "I'm a bunny!"),
        ],
        art: EASTER,
    },
    Party {
        when: Days((10, 24), (10, 31)),
        hello: ("¡Feliz Halloween", "Happy Halloween"),
        phrases: &[
            ("¿Truco o trato?", "Trick or treat?"),
            ("¡Buuu!", "Boo!"),
            ("¿Te he asustado?", "Did I scare you?"),
        ],
        art: HALLOWEEN,
    },
    Party {
        when: Days((11, 1), (11, 2)),
        hello: ("¡Feliz Día de Muertos", "Happy Day of the Dead"),
        phrases: &[
            ("¡Qué bonitas flores!", "Such pretty flowers!"),
            ("¡Pan de muerto!", "Pan de muerto!"),
            ("Hoy recordamos a todos", "Today we remember them"),
        ],
        art: DAY_OF_THE_DEAD,
    },
    Party {
        when: Days((12, 1), (12, 26)),
        hello: ("¡Feliz Navidad", "Merry Christmas"),
        phrases: &[
            ("¡Feliz Navidad!", "Merry Christmas!"),
            ("¿Me has traído un regalo?", "Did you bring me a gift?"),
            ("¡Jo, jo, jo!", "Ho, ho, ho!"),
        ],
        art: CHRISTMAS,
    },
];

/// La fiesta de ese día, si hay.
pub fn on(year: u16, month: u16, day: u16) -> Option<&'static Party> {
    PARTIES.iter().find(|party| match party.when {
        Days(from, to) => (from..=to).contains(&(month, day)),
        // Solo cae en marzo o abril: los dos se cuentan desde el 1 de marzo.
        HolyWeek => {
            let sunday = easter(year);
            (3..=4).contains(&month) && (sunday - 6..=sunday).contains(&((month - 3) * 31 + day))
        }
    })
}

/// Domingo de Pascua, en días desde el 1 de marzo, que es el 1. Es el cálculo de Butcher.
fn easter(year: u16) -> u16 {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let g = (8 * b + 13) / 25;
    let h = (19 * a + b - b / 4 - g + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 19 * l) / 433;
    let month = (h + l - 7 * m + 90) / 25;
    let day = (h + l - 7 * m + 33 * month + 19) % 32;
    (month - 3) * 31 + day
}

impl Party {
    /// Sustituye al «¡Hola» del saludo.
    pub fn hello(&self) -> &'static str {
        tr(self.hello.0, self.hello.1)
    }

    pub fn phrase(&self, random: u64) -> &'static str {
        let (spanish, english) = self.phrases[random as usize % self.phrases.len()];
        tr(spanish, english)
    }
}

/// Los dibujos de una fiesta, sin ampliar.
pub struct Costume {
    pub party: &'static Party,
    hat: Sprite,
    small_hat: Sprite,
    /// Lo que cae al hacerle clic, con un fotograma por cada uno de esa animación.
    effect: Vec<Sprite>,
}

impl Costume {
    pub fn load(party: &'static Party, effect_frames: usize) -> Result<Self, Box<dyn Error>> {
        let one = |png| Ok::<_, Box<dyn Error>>(Sprite::load_strip(png, 1, 1)?.swap_remove(0));
        Ok(Self {
            party,
            hat: one(party.art.hat)?,
            small_hat: one(party.art.small_hat)?,
            effect: Sprite::load_strip(party.art.effect, effect_frames, 1)?,
        })
    }

    /// `frame` con el gorro movido a `head` y, por detrás, lo que cae en el fotograma `falling`.
    /// Devuelve también las filas que le ha añadido por arriba.
    pub fn dress(
        &self,
        frame: &Sprite,
        [x, y]: [i32; 2],
        small: bool,
        falling: Option<usize>,
    ) -> (Sprite, usize) {
        let mut dressed = Sprite::blank(frame.width, frame.height + ABOVE);
        if let Some(effect) = falling.and_then(|index| self.effect.get(index)) {
            dressed.put(effect, 0, 0);
        }
        dressed.put(frame, 0, ABOVE as i32);
        dressed.put(self.hat(small), x, y);
        (dressed, ABOVE)
    }

    /// Filas entre el borde de arriba del fotograma y la punta del gorro, sin mover.
    /// Negativas si sobresale.
    pub fn headroom(&self, small: bool) -> i32 {
        self.hat(small).headroom() as i32 - ABOVE as i32
    }

    fn hat(&self, small: bool) -> &Sprite {
        if small { &self.small_hat } else { &self.hat }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{character, character::Character, state::Reaction};

    #[test]
    fn each_party_has_its_days() {
        let hello = |year, month, day| on(year, month, day).map(|party| party.hello.0);
        assert_eq!(hello(2026, 12, 29), None);
        assert_eq!(hello(2026, 12, 30), Some("¡Felices fiestas"));
        assert_eq!(hello(2026, 12, 31), Some("¡Felices fiestas"));
        assert_eq!(hello(2027, 1, 1), Some("¡Feliz año nuevo"));
        assert_eq!(hello(2027, 1, 2), Some("¡Feliz año nuevo"));
        assert_eq!(hello(2027, 1, 3), None);
        assert_eq!(hello(2027, 2, 14), Some("¡Feliz San Valentín"));
        assert_eq!(hello(2027, 2, 15), None);
        assert_eq!(hello(2027, 10, 31), Some("¡Feliz Halloween"));
        assert_eq!(hello(2027, 11, 1), Some("¡Feliz Día de Muertos"));
        assert_eq!(hello(2027, 12, 1), Some("¡Feliz Navidad"));
        assert_eq!(hello(2027, 12, 27), None);
    }

    #[test]
    fn easter_moves_every_year() {
        let days = |year| {
            let all = (1..=12).flat_map(|month| (1..=31).map(move |day| (month, day)));
            let mut days = all.filter(|&(m, d)| on(year, m, d).is_some_and(|p| p.when == HolyWeek));
            (days.next().unwrap(), days.next_back().unwrap())
        };
        assert_eq!(days(2024), ((3, 25), (3, 31)));
        assert_eq!(days(2026), ((3, 30), (4, 5))); // a caballo entre los dos meses
        assert_eq!(days(2027), ((3, 22), (3, 28)));
        assert_eq!(days(2028), ((4, 10), (4, 16)));
        assert_eq!(days(2038), ((4, 19), (4, 25))); // lo más tarde que puede ser
    }

    #[test]
    fn every_costume_fits_every_character() {
        for party in PARTIES {
            for entry in character::list() {
                let character = Character::load(entry.id).unwrap();
                let cheering = &character.cheering;
                let costume = Costume::load(party, cheering.frames.len()).unwrap();
                let happy = character.reaction(Reaction::Happy);
                assert_eq!(cheering.durations_ms, happy.durations_ms);
                for (index, frame) in cheering.frames.iter().enumerate() {
                    let (head, small) = (cheering.heads[index], character.small_hat);
                    let (dressed, above) = costume.dress(frame, head, small, Some(index));
                    assert_eq!((dressed.width, dressed.height), (56, 90));
                    // Nada del gorro se corta y el personaje sigue debajo, en su sitio.
                    let hat = costume.hat(small);
                    assert!(hat.headroom() as i32 + head[1] >= 0, "{}", entry.id);
                    let feet =
                        |sprite: &Sprite| sprite.pixels[sprite.pixels.len() - 560..].to_vec();
                    let same = feet(frame).into_iter().zip(feet(&dressed));
                    assert!(
                        same.filter(|(old, _)| *old != 0)
                            .all(|(old, new)| old == new)
                    );
                    assert_eq!(above, ABOVE);
                }
            }
        }
    }
}
