use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Awake,
    Asleep,
    Dancing,
}

/// Qué hace Finny según lo que pasa en el PC. La música manda sobre el sueño.
pub fn decide(music: bool, idle: Duration, sleep_after: Duration) -> State {
    if music {
        State::Dancing
    } else if idle >= sleep_after {
        State::Asleep
    } else {
        State::Awake
    }
}

/// Cuánto esperar para volver a mirar la inactividad; bailando no hace falta.
pub fn next_check(state: State, idle: Duration, sleep_after: Duration) -> Option<Duration> {
    match state {
        State::Awake => Some(sleep_after.saturating_sub(idle)),
        State::Asleep => Some(Duration::from_secs(1)),
        State::Dancing => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Duration = Duration::from_secs(300);

    #[test]
    fn sleeps_only_after_the_limit() {
        assert_eq!(decide(false, Duration::ZERO, LIMIT), State::Awake);
        assert_eq!(decide(false, Duration::from_secs(299), LIMIT), State::Awake);
        assert_eq!(decide(false, LIMIT, LIMIT), State::Asleep);
    }

    #[test]
    fn music_wins_over_sleep() {
        assert_eq!(decide(true, Duration::ZERO, LIMIT), State::Dancing);
        assert_eq!(decide(true, LIMIT * 2, LIMIT), State::Dancing);
    }

    #[test]
    fn checks_again_right_when_it_could_fall_asleep() {
        let idle = Duration::from_secs(100);
        let wait = |state, idle| next_check(state, idle, LIMIT);
        assert_eq!(wait(State::Awake, idle), Some(Duration::from_secs(200)));
        assert_eq!(wait(State::Asleep, LIMIT), Some(Duration::from_secs(1)));
        assert_eq!(wait(State::Dancing, idle), None);
    }
}
