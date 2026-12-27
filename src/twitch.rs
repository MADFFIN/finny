//! Lee el chat de un canal de Twitch y busca comandos. No inicia sesión, no escribe en el chat
//! y no guarda ni enseña lo que dice la gente.
use crate::{state::Reaction, update};
use std::{
    error::Error,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use windows::Win32::Networking::WinHttp::*;

/// Lo que se le puede pedir desde el chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Dance,
    Do(Reaction),
}

/// Aviso de que ya está dentro del chat. Los demás avisos son un puesto en `COMMANDS`.
pub const JOINED: usize = usize::MAX;

/// Lo que se escribe en el chat y lo que hace.
const COMMANDS: [(&str, Request); 11] = [
    ("!baila", Request::Dance),
    ("!saluda", Request::Do(Reaction::Waving)),
    ("!salta", Request::Do(Reaction::Hopping)),
    ("!come", Request::Do(Reaction::Eating)),
    ("!estirate", Request::Do(Reaction::Stretching)),
    ("!estírate", Request::Do(Reaction::Stretching)),
    ("!dance", Request::Dance),
    ("!wave", Request::Do(Reaction::Waving)),
    ("!jump", Request::Do(Reaction::Hopping)),
    ("!eat", Request::Do(Reaction::Eating)),
    ("!stretch", Request::Do(Reaction::Stretching)),
];

/// Twitch da señales de vida cada 5 minutos: con más silencio, la conexión se ha perdido.
const SILENCE_MS: i32 = 6 * 60 * 1000;

/// El canal de lo que escriba el usuario: su nombre, con «@» o la dirección entera.
pub fn channel(text: &str) -> Option<String> {
    let text = text.trim().trim_end_matches('/').to_lowercase();
    let name = text.rsplit('/').next()?.trim_start_matches('@');
    let valid = |c: char| c.is_ascii_alphanumeric() || c == '_';
    ((1..=25).contains(&name.len()) && name.chars().all(valid)).then(|| name.into())
}

/// Lo que pide un aviso de `watch`.
pub fn requested(notice: usize) -> Option<Request> {
    COMMANDS.get(notice).map(|&(_, request)| request)
}

/// Lee `channel` en su propio hilo hasta que se suelte lo que devuelve.
pub fn watch(channel: String, notify: impl Fn(usize) + Send + 'static) -> Reader {
    let stop = Arc::new(AtomicBool::new(false));
    let reader = Reader(stop.clone());
    thread::spawn(move || {
        let mut wait = Duration::from_secs(5);
        while !stop.load(Ordering::Relaxed) {
            let result = read(&channel, |notice| {
                wait = Duration::from_secs(5);
                if !stop.load(Ordering::Relaxed) {
                    notify(notice);
                }
                !stop.load(Ordering::Relaxed)
            });
            if let Err(error) = result {
                eprintln!("se cortó el chat de Twitch: {error}");
            }
            thread::sleep(wait);
            wait = (wait * 2).min(Duration::from_secs(5 * 60));
        }
    });
    reader
}

/// Mientras existe, se lee el chat.
// shortcut: al soltarlo, la conexión sigue abierta sin hacer nada hasta la próxima señal de
// Twitch (5 minutos como mucho), cerrarla al momento si algún día se cambia a menudo de canal
pub struct Reader(Arc<AtomicBool>);

impl Drop for Reader {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Se conecta y lee hasta que se corta o `notify` devuelve `false`.
fn read(channel: &str, mut notify: impl FnMut(usize) -> bool) -> Result<(), Box<dyn Error>> {
    let chat = Socket::open("irc-ws.chat.twitch.tv")?;
    // Con este nombre, Twitch deja leer sin cuenta.
    chat.send("NICK justinfan48213")?;
    chat.send(&format!("JOIN #{channel}"))?;
    let mut pending = Vec::new();
    loop {
        chat.receive(&mut pending)?;
        // Un mensaje puede llegar partido: solo se leen las líneas completas.
        while let Some(end) = pending.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end();
            let notice = if let Some(token) = line.strip_prefix("PING ") {
                chat.send(&format!("PONG {token}"))?;
                None
            } else if line.split(' ').nth(1) == Some("366") {
                Some(JOINED)
            } else {
                command(line)
            };
            if let Some(notice) = notice
                && !notify(notice)
            {
                return Ok(());
            }
        }
        if pending.len() > 64 << 10 {
            return Err("línea demasiado larga".into());
        }
    }
}

/// El puesto en `COMMANDS` de lo que pide una línea como `:ana!ana@ana.tmi.twitch.tv PRIVMSG #canal :!baila`.
fn command(line: &str) -> Option<usize> {
    let mut parts = line.splitn(4, ' ');
    if parts.nth(1)? != "PRIVMSG" {
        return None;
    }
    let text = parts.nth(1)?.strip_prefix(':')?;
    let word = text.split_whitespace().next()?.to_lowercase();
    COMMANDS.iter().position(|(command, _)| *command == word)
}

/// Conexión segura que se cierra sola.
struct Socket {
    socket: update::Handle,
    _connection: update::Connection,
}

impl Socket {
    fn open(host: &str) -> windows::core::Result<Self> {
        unsafe {
            let connection = update::connect(host, "/")?;
            let request = connection.request.0;
            WinHttpSetTimeouts(request, 0, 60_000, 30_000, SILENCE_MS)?;
            WinHttpSetOption(Some(request), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, None)?;
            WinHttpSendRequest(request, None, None, 0, 0, 0)?;
            WinHttpReceiveResponse(request, std::ptr::null_mut())?;
            let socket = update::Handle::new(WinHttpWebSocketCompleteUpgrade(request, None))?;
            Ok(Self {
                socket,
                _connection: connection,
            })
        }
    }

    fn send(&self, line: &str) -> windows::core::Result<()> {
        let kind = WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE;
        let line = format!("{line}\r\n");
        let error = unsafe { WinHttpWebSocketSend(self.socket.0, kind, Some(line.as_bytes())) };
        windows::Win32::Foundation::WIN32_ERROR(error).ok()
    }

    /// Espera a que llegue algo y lo añade a `data`.
    fn receive(&self, data: &mut Vec<u8>) -> Result<(), Box<dyn Error>> {
        let mut buffer = [0u8; 4096];
        let (mut read, mut kind) = (0, Default::default());
        let error = unsafe {
            WinHttpWebSocketReceive(
                self.socket.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                &mut kind,
            )
        };
        windows::Win32::Foundation::WIN32_ERROR(error).ok()?;
        if kind == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE {
            return Err("Twitch cerró la conexión".into());
        }
        data.extend_from_slice(&buffer[..read as usize]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_channel_in_what_people_paste() {
        for text in ["Finny_TV", " @finny_tv ", "https://www.twitch.tv/finny_tv/"] {
            assert_eq!(channel(text).as_deref(), Some("finny_tv"), "{text}");
        }
        for text in ["", "dos palabras", "ñandú", "a\r\nJOIN #b", &"a".repeat(26)] {
            assert_eq!(channel(text), None, "{text}");
        }
    }

    #[test]
    fn only_obeys_commands_at_the_start_of_a_message() {
        let said = |text| {
            requested(command(&format!(
                ":a!a@a.tmi.twitch.tv PRIVMSG #canal :{text}"
            ))?)
        };
        assert_eq!(said("!baila"), Some(Request::Dance));
        assert_eq!(said("!dance"), Some(Request::Dance));
        assert_eq!(said("!Salta porfa"), Some(Request::Do(Reaction::Hopping)));
        assert_eq!(said("!ESTÍRATE"), Some(Request::Do(Reaction::Stretching)));
        for text in [
            "baila",
            "di !baila",
            "!bailar",
            "",
            ":",
            "PRIVMSG #x :!baila",
        ] {
            assert_eq!(said(text), None, "{text}");
        }
        assert_eq!(command(":tmi.twitch.tv NOTICE #canal :!baila"), None);
        assert_eq!(command(""), None);
    }
}
