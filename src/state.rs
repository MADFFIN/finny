use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Awake,
    Asleep,
    Dancing,
    Watching,
    Gaming,
    GamingWithMusic,
}

/// Paso entre dos estados: sacar algo o guardarlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// El estado en el que se usa lo que saca o guarda.
    pub item: State,
    /// Guardarlo es sacarlo al revés.
    pub back: bool,
    /// Cómo queda al acabar.
    pub to: State,
}

impl State {
    /// Desde dónde se llega. Para jugar con música se pone antes los audífonos, como para bailar.
    fn before(self) -> Option<Self> {
        match self {
            Self::Awake => None,
            Self::GamingWithMusic => Some(Self::Dancing),
            _ => Some(Self::Awake),
        }
    }
}

/// Lo siguiente que hace para pasar de `from` a `to`; `None` si ya está.
pub fn next_step(from: State, to: State) -> Option<Step> {
    if from == to {
        return None;
    }
    let mut next = to;
    while let Some(before) = next.before() {
        if before == from {
            return Some(Step {
                item: next,
                back: false,
                to: next,
            });
        }
        next = before;
    }
    // Lo que tiene no sirve para lo que viene: lo guarda.
    from.before().map(|before| Step {
        item: from,
        back: true,
        to: before,
    })
}

/// Animación que se ve un momento por encima del estado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Happy,
    Dizzy,
    Dragged,
    Landing,
    Waking,
    Looking,
    Waving,
    Stretching,
    Hopping,
    Eating,
    /// Le pasan el ratón por la cabeza.
    Petted,
    WalkingLeft,
    WalkingRight,
}

/// Lo que hace por su cuenta cuando está despierto y tranquilo.
const ACTIONS: [Reaction; 5] = [
    Reaction::Looking,
    Reaction::Waving,
    Reaction::Stretching,
    Reaction::Hopping,
    Reaction::Eating,
];

/// Elige al azar qué hacer, distinto de `last`, y los milisegundos hasta la siguiente vez.
pub fn next_action(last: Option<Reaction>, random: u64) -> (Reaction, u32) {
    let others = ACTIONS.into_iter().filter(|&action| Some(action) != last);
    let count = others.clone().count();
    let action = others.cycle().nth(random as usize % count);
    (
        action.expect("hay varias acciones"),
        next_wait(random >> 32),
    )
}

/// Entre 20 y 60 segundos.
pub fn next_wait(random: u64) -> u32 {
    20_000 + (random % 40_001) as u32
}

impl Reaction {
    /// Responde al ratón: se termina aunque cambie lo que pasa en el PC.
    pub fn is_answer(self) -> bool {
        matches!(
            self,
            Self::Happy | Self::Dizzy | Self::Dragged | Self::Landing | Self::Petted
        )
    }

    pub fn is_walking(self) -> bool {
        matches!(self, Self::WalkingLeft | Self::WalkingRight)
    }

    /// Cuántas veces se repite; `None` si dura hasta que se le suelta o llega.
    pub fn rounds(self) -> Option<usize> {
        match self {
            Self::Dragged | Self::WalkingLeft | Self::WalkingRight => None,
            Self::Dizzy => Some(3),
            _ => Some(1),
        }
    }
}

/// Clics seguidos que lo marean, y cuánto puede pasar entre uno y otro.
const DIZZY_CLICKS: u32 = 5;
const CLICK_GAP_MS: u32 = 600;

/// Cuenta los clics seguidos para saber cuándo se marea.
#[derive(Clone, Copy, Default)]
pub struct Clicks {
    last_ms: u32,
    count: u32,
}

impl Clicks {
    /// Apunta un clic hecho en `now_ms` y dice cómo reacciona.
    pub fn add(&mut self, now_ms: u32) -> Reaction {
        let close = now_ms.wrapping_sub(self.last_ms) <= CLICK_GAP_MS;
        self.count = if close { self.count + 1 } else { 1 };
        self.last_ms = now_ms;
        if self.count < DIZZY_CLICKS {
            return Reaction::Happy;
        }
        self.count = 0;
        Reaction::Dizzy
    }
}

/// Cambios de sentido seguidos que son una caricia, y cuánto puede pasar entre uno y otro.
const PET_TURNS: u32 = 3;
const TURN_GAP_MS: u32 = 500;

/// Sigue al ratón por encima de la cabeza para saber si lo está acariciando.
#[derive(Clone, Copy, Default)]
pub struct Strokes {
    /// Hasta dónde ha llegado en el sentido en el que va.
    end: i32,
    leftwards: bool,
    last_ms: u32,
    turns: u32,
}

impl Strokes {
    /// Apunta dónde está el ratón en `now_ms`; moverse menos de `least` no es cambiar de sentido.
    pub fn add(&mut self, now_ms: u32, x: i32, least: i32) {
        let back = if self.leftwards {
            x - self.end
        } else {
            self.end - x
        };
        if back <= 0 {
            self.end = x;
        } else if back >= least {
            self.turns = if self.recent(now_ms) {
                self.turns + 1
            } else {
                1
            };
            self.last_ms = now_ms;
            self.end = x;
            self.leftwards = !self.leftwards;
        }
    }

    /// Si lo está acariciando.
    pub fn petting(&self, now_ms: u32) -> bool {
        self.turns >= PET_TURNS && self.recent(now_ms)
    }

    fn recent(&self, now_ms: u32) -> bool {
        now_ms.wrapping_sub(self.last_ms) <= TURN_GAP_MS
    }
}

/// Lo que se está reproduciendo en el PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Silence,
    Music,
    /// Todo lo que suena y no es música: también pódcast y directos.
    Video,
}

/// Qué hace Finny según lo que pasa en el PC. El juego manda sobre lo que suena, y eso sobre el sueño.
pub fn decide(game: bool, sound: Sound, idle: Duration, sleep_after: Duration) -> State {
    match sound {
        Sound::Music if game => State::GamingWithMusic,
        _ if game => State::Gaming,
        Sound::Music => State::Dancing,
        Sound::Video => State::Watching,
        Sound::Silence if idle >= sleep_after => State::Asleep,
        Sound::Silence => State::Awake,
    }
}

/// Si puede cerrarse unos segundos para actualizarse sin molestar.
pub fn can_restart(state: State) -> bool {
    !matches!(
        state,
        State::Gaming | State::GamingWithMusic | State::Watching
    )
}

/// Cuánto esperar para volver a mirar la inactividad; solo hace falta si puede dormirse o despertar.
pub fn next_check(state: State, idle: Duration, sleep_after: Duration) -> Option<Duration> {
    match state {
        State::Awake => Some(sleep_after.saturating_sub(idle)),
        State::Asleep => Some(Duration::from_secs(1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Duration = Duration::from_secs(300);

    #[test]
    fn sleeps_only_after_the_limit() {
        assert_eq!(
            decide(false, Sound::Silence, Duration::ZERO, LIMIT),
            State::Awake
        );
        assert_eq!(
            decide(false, Sound::Silence, Duration::from_secs(299), LIMIT),
            State::Awake
        );
        assert_eq!(decide(false, Sound::Silence, LIMIT, LIMIT), State::Asleep);
    }

    #[test]
    fn sound_wins_over_sleep() {
        assert_eq!(
            decide(false, Sound::Music, Duration::ZERO, LIMIT),
            State::Dancing
        );
        assert_eq!(
            decide(false, Sound::Music, LIMIT * 2, LIMIT),
            State::Dancing
        );
        assert_eq!(
            decide(false, Sound::Video, Duration::ZERO, LIMIT),
            State::Watching
        );
        assert_eq!(
            decide(false, Sound::Video, LIMIT * 2, LIMIT),
            State::Watching
        );
    }

    #[test]
    fn games_win_over_everything_else() {
        let gaming = |sound| decide(true, sound, LIMIT * 2, LIMIT);
        assert_eq!(gaming(Sound::Silence), State::Gaming);
        assert_eq!(gaming(Sound::Video), State::Gaming);
        assert_eq!(gaming(Sound::Music), State::GamingWithMusic);
    }

    #[test]
    fn takes_out_only_what_it_needs() {
        use State::*;
        let path = |mut from, to| {
            let mut steps = Vec::new();
            while let Some(step) = next_step(from, to) {
                steps.push((step.item, step.back));
                from = step.to;
            }
            assert_eq!(from, to);
            steps
        };
        assert_eq!(path(Awake, Watching), [(Watching, false)]);
        assert_eq!(path(Watching, Awake), [(Watching, true)]);
        assert_eq!(path(Dancing, GamingWithMusic), [(GamingWithMusic, false)]);
        assert_eq!(path(GamingWithMusic, Dancing), [(GamingWithMusic, true)]);
        assert_eq!(
            path(Watching, GamingWithMusic),
            [(Watching, true), (Dancing, false), (GamingWithMusic, false)]
        );
        let all = [Awake, Asleep, Dancing, Watching, Gaming, GamingWithMusic];
        for from in all {
            for to in all {
                assert!(path(from, to).len() <= 3);
            }
        }
    }

    #[test]
    fn many_quick_clicks_make_it_dizzy() {
        let mut clicks = Clicks::default();
        let mut add = |times: [u32; 5]| times.map(|now| clicks.add(now));
        let happy = [Reaction::Happy; 5];
        assert_eq!(add([10_000, 11_000, 12_000, 13_000, 14_000]), happy);
        let quick = add([20_000, 20_300, 20_600, 20_900, 21_200]);
        assert_eq!((&quick[..4], quick[4]), (&happy[..4], Reaction::Dizzy));
        // Después de marearse vuelve a contar desde cero.
        assert_eq!(add([21_300, 21_400, 21_500, 21_600, 30_000]), happy);
    }

    #[test]
    fn stroking_the_head_is_petting_but_passing_by_is_not() {
        let petted = |moves: &[(u32, i32)]| {
            let mut strokes = Strokes::default();
            moves.iter().any(|&(now, x)| {
                strokes.add(now, x, 12);
                strokes.petting(now)
            })
        };
        assert!(petted(&[
            (9000, 20),
            (9100, 60),
            (9300, 25),
            (9500, 60),
            (9700, 20)
        ]));
        // De largo, muy despacio o con el pulso regular.
        assert!(!petted(&[(9000, 0), (9050, 40), (9100, 80), (9150, 110)]));
        assert!(!petted(&[
            (9000, 60),
            (9600, 20),
            (10200, 60),
            (10800, 20),
            (11400, 60)
        ]));
        assert!(!petted(&[
            (9000, 50),
            (9050, 45),
            (9100, 50),
            (9150, 44),
            (9200, 50),
            (9250, 45)
        ]));
    }

    #[test]
    fn acts_at_random_without_repeating() {
        let mut last = None;
        let mut seen = Vec::new();
        for n in 0..1000_u64 {
            // Mezcla los bits: sin esto los últimos siguen un ciclo fijo.
            let random = n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let random = random ^ (random >> 29);
            let (action, wait) = next_action(last, random);
            assert_ne!(Some(action), last);
            assert!((20_000..=60_000).contains(&wait));
            if !seen.contains(&action) {
                seen.push(action);
            }
            last = Some(action);
        }
        assert_eq!(seen.len(), ACTIONS.len());
    }

    #[test]
    fn checks_again_right_when_it_could_fall_asleep() {
        let idle = Duration::from_secs(100);
        let wait = |state, idle| next_check(state, idle, LIMIT);
        assert_eq!(wait(State::Awake, idle), Some(Duration::from_secs(200)));
        assert_eq!(wait(State::Asleep, LIMIT), Some(Duration::from_secs(1)));
        assert_eq!(wait(State::Dancing, idle), None);
        assert_eq!(wait(State::Watching, idle), None);
    }
}
