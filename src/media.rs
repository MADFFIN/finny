use crate::{
    game,
    music::{Rules, Track},
    state::Sound,
};
use std::sync::mpsc::{Sender, channel};
use windows::{
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as SessionManager,
        GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    core::{HSTRING, Result},
};

enum Event {
    /// Una aplicación empezó o dejó de ofrecer datos de reproducción.
    Sessions,
    /// Cambió algo dentro de una sesión: pausa, canción...
    Session,
}

/// Llama a `on_change` con las sesiones multimedia al empezar y cada vez que cambian.
/// Bloquea el hilo, que duerme entre un aviso de Windows y el siguiente.
pub fn watch(mut on_change: impl FnMut(&[Session])) -> Result<()> {
    let manager = SessionManager::RequestAsync()?.join()?;
    let (events, inbox) = channel();
    let sender = events.clone();
    manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = sender.send(Event::Sessions);
        Ok(())
    }))?;

    let mut subscriptions = subscribe(&manager, &events)?;
    loop {
        let sessions: Vec<_> = subscriptions.iter().map(|s| s.session.clone()).collect();
        on_change(&sessions);

        let Ok(first) = inbox.recv() else {
            return Ok(());
        };
        // Un cambio de canción provoca varios avisos seguidos: se atienden juntos.
        let sessions_changed = std::iter::once(first)
            .chain(inbox.try_iter())
            .fold(false, |found, event| {
                found | matches!(event, Event::Sessions)
            });
        if sessions_changed {
            subscriptions = subscribe(&manager, &events)?;
        }
    }
}

struct Subscription {
    session: Session,
    playback: i64,
    properties: i64,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = self.session.RemovePlaybackInfoChanged(self.playback);
        let _ = self.session.RemoveMediaPropertiesChanged(self.properties);
    }
}

fn subscribe(manager: &SessionManager, events: &Sender<Event>) -> Result<Vec<Subscription>> {
    let subscribe_one = |session: Session| -> Result<Subscription> {
        let (on_playback, on_properties) = (events.clone(), events.clone());
        Ok(Subscription {
            playback: session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                let _ = on_playback.send(Event::Session);
                Ok(())
            }))?,
            properties: session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = on_properties.send(Event::Session);
                Ok(())
            }))?,
            session,
        })
    };
    // Una sesión puede cerrarse justo ahora: se ignora y llegará otro aviso.
    Ok(manager
        .GetSessions()?
        .into_iter()
        .filter_map(|session| subscribe_one(session).ok())
        .collect())
}

/// Qué se está reproduciendo. Si suenan varias cosas, la música manda.
pub fn current_sound(sessions: &[Session], rules: &Rules) -> Sound {
    let mut playing = sessions
        .iter()
        .filter(|session| status(session) == Some(Status::Playing))
        .peekable();
    if playing.peek().is_none() {
        Sound::Silence
    } else if playing.any(|session| rules.is_music(&track(session))) {
        Sound::Music
    } else {
        Sound::Video
    }
}

/// Los datos que falten quedan vacíos.
fn track(session: &Session) -> Track {
    let media = session.TryGetMediaPropertiesAsync().and_then(|m| m.join());
    let text = |get: fn(&Properties) -> Result<HSTRING>| {
        let value = media.as_ref().ok().and_then(|media| get(media).ok());
        value.unwrap_or_default().to_string_lossy()
    };
    Track {
        app_id: app_id(session),
        title: text(Properties::Title),
        artist: text(Properties::Artist),
        album: text(Properties::AlbumTitle),
    }
}

fn app_id(session: &Session) -> String {
    session
        .SourceAppUserModelId()
        .unwrap_or_default()
        .to_string_lossy()
}

fn status(session: &Session) -> Option<Status> {
    session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()
}

/// Modo diagnóstico: escribe en la consola todo lo que envía cada aplicación. No guarda nada.
pub fn diagnose(rules: &Rules, games: game::Detector) -> Result<()> {
    println!("Mirando lo que suena y qué programa está delante. Ctrl+C para salir.");
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            let window = game::foreground();
            if window != last {
                if let Some(window) = &window {
                    let game = if games.is_game(window) { "sí" } else { "no" };
                    let full = if window.fullscreen { "sí" } else { "no" };
                    println!(
                        "\ndelante: {}, pantalla completa: {full}, juego: {game}",
                        window.app
                    );
                }
                last = window;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
    let start = std::time::Instant::now();
    watch(|sessions| {
        println!(
            "\n[{:.1} s] sesiones: {}, suena: {}",
            start.elapsed().as_secs_f32(),
            sessions.len(),
            match current_sound(sessions, rules) {
                Sound::Silence => "nada",
                Sound::Music => "música",
                Sound::Video => "vídeo",
            }
        );
        for session in sessions {
            if let Err(error) = print_session(session) {
                println!("  {}: sin datos ({error})", app_id(session));
            }
        }
    })
}

fn print_session(session: &Session) -> Result<()> {
    let status = match status(session) {
        Some(Status::Playing) => "sonando",
        Some(Status::Paused) => "en pausa",
        Some(Status::Stopped) => "parado",
        Some(Status::Changing) => "cambiando",
        Some(Status::Opened) => "abierto",
        _ => "cerrado",
    };
    println!("  {}: {status}", app_id(session));

    let media = session.TryGetMediaPropertiesAsync()?.join()?;
    let kind = media.PlaybackType().and_then(|kind| kind.Value());
    let genres: Vec<_> = media
        .Genres()?
        .into_iter()
        .map(|g| g.to_string_lossy())
        .collect();
    let timeline = session.GetTimelineProperties()?;
    let seconds = (timeline.EndTime()?.duration - timeline.StartTime()?.duration) / 10_000_000;
    println!("    tipo:     {}", kind.map_or(-1, |kind| kind.0));
    println!("    título:   {:?}", media.Title()?.to_string_lossy());
    println!("    subtít.:  {:?}", media.Subtitle()?.to_string_lossy());
    println!("    artista:  {:?}", media.Artist()?.to_string_lossy());
    println!("    álbum:    {:?}", media.AlbumTitle()?.to_string_lossy());
    println!("    art. álb: {:?}", media.AlbumArtist()?.to_string_lossy());
    println!("    pista:    {}", media.TrackNumber()?);
    println!("    géneros:  {genres:?}");
    println!("    duración: {seconds} s");
    Ok(())
}
