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
    fn checks_again_right_when_it_could_fall_asleep() {
        let idle = Duration::from_secs(100);
        let wait = |state, idle| next_check(state, idle, LIMIT);
        assert_eq!(wait(State::Awake, idle), Some(Duration::from_secs(200)));
        assert_eq!(wait(State::Asleep, LIMIT), Some(Duration::from_secs(1)));
        assert_eq!(wait(State::Dancing, idle), None);
        assert_eq!(wait(State::Watching, idle), None);
    }
}
