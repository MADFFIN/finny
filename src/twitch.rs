//! Lee el chat de un canal de Twitch y busca comandos, suscripciones y raids. No inicia sesión,
//! no escribe en el chat y no guarda ni enseña lo que dice la gente.
use crate::{lang::tr, state::Reaction, update};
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

/// Algo que agradecer en directo. `name` está vacío si es anónimo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Thanks {
    /// Una suscripción, nueva o renovada, o un regalo suelto.
    Sub {
        name: String,
    },
    /// Muchas suscripciones regaladas a la vez.
    Gifts {
        name: String,
        count: u32,
    },
    Raid {
        name: String,
        viewers: u32,
    },
}

impl Thanks {
    pub fn text(&self) -> String {
        match self {
            Self::Sub { name } if name.is_empty() => tr("¡Gracias!", "Thank you!").into(),
            Self::Sub { name } => format!("{}, {name}!", tr("¡Gracias", "Thank you")),
            Self::Gifts { name, count } if name.is_empty() => tr(
                format!("¡Regalan {count}! ¡Gracias!"),
                format!("{count} gift subs! Thanks!"),
            ),
            Self::Gifts { name, count } => tr(
                format!("¡{name} regala {count}!"),
                format!("{name} gifted {count}!"),
            ),
            Self::Raid { name, viewers } => tr(
                format!("¡{name} llega con {viewers}!"),
                format!("{name} raids with {viewers}!"),
            ),
        }
    }

    pub fn reaction(&self) -> Reaction {
        match self {
            Self::Raid { .. } => Reaction::Waving,
            _ => Reaction::Happy,
        }
    }
}

/// Lo que cuenta el hilo que lee el chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Ya está dentro del chat.
    Joined,
    Request(Request),
    Thanks(Thanks),
}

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

/// Lee `channel` en su propio hilo hasta que se suelte lo que devuelve.
pub fn watch(channel: String, notify: impl Fn(Notice) + Send + 'static) -> Reader {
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
fn read(channel: &str, mut notify: impl FnMut(Notice) -> bool) -> Result<(), Box<dyn Error>> {
    let chat = Socket::open("irc-ws.chat.twitch.tv")?;
    // Sin esto no llegan las suscripciones ni las raids.
    chat.send("CAP REQ :twitch.tv/commands twitch.tv/tags")?;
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
            let (tags, line) = split_tags(line.trim_end());
            let notice = if let Some(token) = line.strip_prefix("PING ") {
                chat.send(&format!("PONG {token}"))?;
                None
            } else if line.split(' ').nth(1) == Some("366") {
                Some(Notice::Joined)
            } else if let Some(thanks) = thanks(tags, line) {
                Some(Notice::Thanks(thanks))
            } else {
                command(line).map(Notice::Request)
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

/// Separa los datos que Twitch pone delante de una línea, como `@login=ana;msg-id=sub `.
fn split_tags(line: &str) -> (&str, &str) {
    line.strip_prefix('@')
        .and_then(|line| line.split_once(' '))
        .unwrap_or(("", line))
}

/// Lo que hay que agradecer en una línea, si hay algo.
fn thanks(tags: &str, line: &str) -> Option<Thanks> {
    if line.split(' ').nth(1)? != "USERNOTICE" {
        return None;
    }
    let tag = |name| {
        let mut pairs = tags.split(';').filter_map(|pair| pair.split_once('='));
        pairs.find(|(key, _)| *key == name).map(|(_, value)| value)
    };
    let number = |name| tag(name)?.parse().ok();
    let login = tag("login")?;
    let name = match tag("display-name") {
        _ if login == "ananonymousgifter" => String::new(),
        Some(name) if !name.is_empty() => name.replace("\\s", " "),
        _ => login.into(),
    };
    match tag("msg-id")? {
        "sub" | "resub" | "giftpaidupgrade" | "anongiftpaidupgrade" | "primepaidupgrade" => {
            Some(Thanks::Sub { name })
        }
        "submysterygift" => {
            let count = number("msg-param-mass-gift-count")?;
            Some(match count {
                1 => Thanks::Sub { name },
                _ => Thanks::Gifts { name, count },
            })
        }
        // Con este dato es de un grupo, que ya se agradece con el aviso de arriba.
        "subgift" if tag("msg-param-community-gift-id").is_none() => Some(Thanks::Sub { name }),
        "raid" => Some(Thanks::Raid {
            name,
            viewers: number("msg-param-viewerCount")?,
        }),
        _ => None,
    }
}

/// Lo que pide una línea como `:ana!ana@ana.tmi.twitch.tv PRIVMSG #canal :!baila`.
fn command(line: &str) -> Option<Request> {
    let mut parts = line.splitn(4, ' ');
    if parts.nth(1)? != "PRIVMSG" {
        return None;
    }
    let text = parts.nth(1)?.strip_prefix(':')?;
    let word = text.split_whitespace().next()?.to_lowercase();
    let found = COMMANDS.iter().find(|(command, _)| *command == word);
    found.map(|&(_, request)| request)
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
        let said = |text| command(&format!(":a!a@a.tmi.twitch.tv PRIVMSG #canal :{text}"));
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

    /// Lo que se agradece tras cada aviso, con las líneas como las manda Twitch.
    fn thanked(notices: &[&str]) -> Vec<Option<Thanks>> {
        let read = |tags: &&str| {
            let line = format!("@badges=;{tags};room-id=1 :tmi.twitch.tv USERNOTICE #canal :hola");
            let (tags, line) = split_tags(&line);
            thanks(tags, line)
        };
        notices.iter().map(read).collect()
    }

    #[test]
    fn thanks_subscriptions_and_raids() {
        let sub = |name: &str| Some(Thanks::Sub { name: name.into() });
        let raid = "display-name=Eva;login=eva;msg-id=raid;msg-param-viewerCount=35";
        let raided = Thanks::Raid {
            name: "Eva".into(),
            viewers: 35,
        };
        assert_eq!(raided.text(), "¡Eva llega con 35!");
        let notices = [
            "display-name=Ana;login=ana;msg-id=sub",
            "display-name=;login=ana;msg-id=resub",
            "display-name=Ana\\sB;login=anab;msg-id=subgift",
            "display-name=AnAnonymousGifter;login=ananonymousgifter;msg-id=subgift",
            raid,
            "display-name=Ana;login=ana;msg-id=announcement",
            "display-name=Ana;login=ana;msg-id=sharedchatnotice;source-msg-id=sub",
            "display-name=Eva;login=eva;msg-id=raid;msg-param-viewerCount=x",
            "msg-id=sub",
        ];
        let expected = [
            sub("Ana"),
            sub("ana"),
            sub("Ana B"),
            sub(""),
            Some(raided),
            None,
            None,
            None,
            None,
        ];
        assert_eq!(thanked(&notices), expected);
    }

    #[test]
    fn thanks_many_gifts_only_once() {
        let many = "display-name=Ana;login=ana;msg-id=submysterygift;msg-param-community-gift-id=7;msg-param-mass-gift-count=2";
        let one = "display-name=Ana;login=ana;msg-id=subgift;msg-param-community-gift-id=7";
        let alone = "display-name=Ana;login=ana;msg-id=subgift";
        let name = || String::from("Ana");
        let gifts = Thanks::Gifts {
            name: name(),
            count: 2,
        };
        assert_eq!(gifts.text(), "¡Ana regala 2!");
        assert_eq!(
            thanked(&[many, one, one, alone]),
            [Some(gifts), None, None, Some(Thanks::Sub { name: name() })]
        );
    }

    #[test]
    fn what_people_write_is_not_a_subscription() {
        let line = "@login=ana;display-name=Ana :a!a@a.tmi.twitch.tv PRIVMSG #canal :!baila";
        let (tags, line) = split_tags(line);
        assert_eq!(command(line), Some(Request::Dance));
        assert_eq!(thanks(tags, line), None);
        let fake = split_tags(":a!a@a PRIVMSG #canal :@msg-id=sub;login=ana x USERNOTICE #canal");
        assert_eq!(thanks(fake.0, fake.1), None);
    }
}
