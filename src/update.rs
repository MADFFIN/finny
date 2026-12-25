//! Busca versiones nuevas en los Releases de GitHub. Solo descarga: no envía ningún dato.
use std::{
    env,
    error::Error,
    ffi::c_void,
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    thread,
    time::Duration,
};
use windows::{
    Data::Json::JsonObject,
    Win32::{
        Networking::WinHttp::*,
        Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash},
    },
    core::{HSTRING, h, w},
};

const LATEST: &str = "https://api.github.com/repos/MADFFIN/finny/releases/latest";
/// Solo se instala lo que venga de aquí.
const DOWNLOADS: &str = "https://github.com/MADFFIN/finny/releases/download/";
/// El instalador ronda 1 MB: algo mucho mayor no es Finny.
const MAX_SIZE: usize = 50 << 20;

const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u16, u16, u16);

impl Version {
    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("la versión de Cargo.toml es válida")
    }

    /// Admite `1.2.3` y `v1.2.3`.
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || parts.next()?.parse().ok();
        let version = Self(next()?, next()?, next()?);
        parts.next().is_none().then_some(version)
    }
}

struct Release {
    version: Version,
    url: String,
    sha256: String,
}

/// Dónde está instalado Finny y qué versión se intentó poner.
pub struct Updater {
    dir: PathBuf,
    /// Si existe, el usuario ha apagado las actualizaciones.
    off_file: PathBuf,
}

impl Updater {
    /// `None` si no lo puso el instalador: la copia del ZIP no se toca.
    pub fn new(root: &Path, off_file: &Path) -> Option<Self> {
        root.join("uninstall.exe").is_file().then(|| Self {
            dir: root.into(),
            off_file: off_file.into(),
        })
    }

    fn attempt_file(&self) -> PathBuf {
        self.dir.join("update.txt")
    }

    /// Al abrirse: si acaba de actualizarse. Quita también el instalador ya usado.
    pub fn just_updated(&self) -> bool {
        let _ = fs::remove_file(installer());
        let attempt = fs::read_to_string(self.attempt_file()).unwrap_or_default();
        let done = Version::parse(attempt.trim()) == Some(Version::current());
        if done {
            let _ = fs::remove_file(self.attempt_file());
        }
        done
    }

    /// Se intentó hace menos de un día y no salió: no insistir a cada rato.
    fn failed_recently(&self) -> bool {
        fs::metadata(self.attempt_file())
            .and_then(|file| file.modified())
            .is_ok_and(|time| time.elapsed().is_ok_and(|elapsed| elapsed < DAY))
    }

    /// Busca en su propio hilo, al minuto de abrirse y luego a diario. `ready` avisa de que
    /// el instalador ya está descargado y comprobado.
    pub fn watch(&self, ready: impl Fn() + Send + 'static) {
        let updater = Self {
            dir: self.dir.clone(),
            off_file: self.off_file.clone(),
        };
        thread::spawn(move || {
            let mut wait = Duration::from_secs(60);
            loop {
                thread::sleep(wait);
                wait = HOUR;
                if updater.off_file.exists() || updater.failed_recently() {
                    continue;
                }
                match download_newer(Version::current()) {
                    Ok(true) => {
                        ready();
                        wait = DAY;
                    }
                    Ok(false) => wait = DAY,
                    Err(error) => eprintln!("no se pudo buscar actualizaciones: {error}"),
                }
            }
        });
    }

    /// Abre el instalador, que cierra Finny, lo sustituye y lo vuelve a abrir.
    pub fn install(&self) -> Result<(), Box<dyn Error>> {
        if self.off_file.exists() {
            return Ok(());
        }
        let version = fs::read_to_string(version_file())?;
        fs::write(self.attempt_file(), version)?;
        Command::new(installer())
            .args(["/S", "/UPDATE"])
            // NSIS quiere la carpeta la última y sin comillas, aunque tenga espacios.
            .raw_arg(format!("/D={}", self.dir.display()))
            .spawn()?;
        Ok(())
    }
}

fn installer() -> PathBuf {
    env::temp_dir().join("Finny-Update.exe")
}

fn version_file() -> PathBuf {
    env::temp_dir().join("Finny-Update.txt")
}

/// Descarga la última versión si es posterior a `current`.
fn download_newer(current: Version) -> Result<bool, Box<dyn Error>> {
    let release = parse_release(&String::from_utf8(get(LATEST)?)?)?;
    if release.version <= current {
        return Ok(false);
    }
    let file = get(&release.url)?;
    if sha256(&file)? != release.sha256 {
        return Err("la descarga no coincide con la huella de GitHub".into());
    }
    fs::write(installer(), file)?;
    let Version(a, b, c) = release.version;
    fs::write(version_file(), format!("{a}.{b}.{c}"))?;
    Ok(true)
}

fn parse_release(json: &str) -> Result<Release, Box<dyn Error>> {
    let release = JsonObject::Parse(&json.into())?;
    let tag = release.GetNamedString(h!("tag_name"))?.to_string_lossy();
    let assets = release.GetNamedArray(h!("assets"))?;
    for index in 0..assets.Size()? {
        let asset = assets.GetObjectAt(index)?;
        let text = |name| {
            asset
                .GetNamedString(name)
                .map(|text| text.to_string_lossy())
        };
        if text(h!("name"))? != "Finny-Setup.exe" {
            continue;
        }
        let url = text(h!("browser_download_url"))?;
        if !url.starts_with(DOWNLOADS) {
            return Err(format!("dirección inesperada: {url}").into());
        }
        let digest = text(h!("digest"))?;
        return Ok(Release {
            version: Version::parse(&tag).ok_or("versión desconocida")?,
            url,
            sha256: digest.strip_prefix("sha256:").ok_or("sin huella")?.into(),
        });
    }
    Err("la versión no trae instalador".into())
}

fn sha256(data: &[u8]) -> windows::core::Result<String> {
    let mut hash = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut hash).ok()? };
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Conexión de WinHTTP que se cierra sola.
pub struct Handle(pub *mut c_void);

impl Handle {
    pub fn new(handle: *mut c_void) -> windows::core::Result<Self> {
        if handle.is_null() {
            return Err(windows::core::Error::from_thread());
        }
        Ok(Self(handle))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Una petición sin enviar. Se cierra en este orden.
pub struct Connection {
    pub request: Handle,
    _server: Handle,
    _session: Handle,
}

/// Prepara una petición segura a `host`.
pub unsafe fn connect(host: &str, path: &str) -> windows::core::Result<Connection> {
    unsafe {
        let proxy = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
        let session = Handle::new(WinHttpOpen(w!("Finny"), proxy, None, None, 0))?;
        let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            server.0,
            w!("GET"),
            &HSTRING::from(path),
            None,
            None,
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        Ok(Connection {
            request,
            _server: server,
            _session: session,
        })
    }
}

/// Descarga una dirección `https`. Windows comprueba el certificado y no acepta pasar a `http`.
fn get(url: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let address = url.strip_prefix("https://").ok_or("solo https")?;
    let (host, path) = address.split_once('/').ok_or("dirección sin ruta")?;
    unsafe {
        let connection = connect(host, &format!("/{path}"))?;
        let request = &connection.request;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, null_mut())?;

        let mut status = 0u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some((&raw mut status).cast()),
            &mut 4,
            null_mut(),
        )?;
        if status != 200 {
            return Err(format!("{host} ha respondido {status}").into());
        }

        let mut data = Vec::new();
        let mut buffer = vec![0u8; 16 << 10];
        loop {
            let mut read = 0;
            let size = buffer.len() as u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), size, &mut read)?;
            if read == 0 {
                return Ok(data);
            }
            data.extend_from_slice(&buffer[..read as usize]);
            if data.len() > MAX_SIZE {
                return Err("descarga demasiado grande".into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_by_number() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("v0.10.0") > version("0.9.9"));
        assert!(version("v1.0.0") > version("0.99.99"));
        assert_eq!(version("v0.2.0"), version("0.2.0"));
        for text in ["", "v1", "1.2", "1.2.3.4", "1.2.3-beta", "a.b.c"] {
            assert!(Version::parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn hashes_like_everyone_else() {
        assert_eq!(
            sha256(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn only_accepts_the_installer_from_its_own_repository() {
        let json = |url: &str| {
            format!(
                r#"{{"tag_name":"v0.3.0","assets":[
                {{"name":"otro.zip","browser_download_url":"x","digest":null}},
                {{"name":"Finny-Setup.exe","browser_download_url":"{url}","digest":"sha256:ab"}}]}}"#
            )
        };
        let good = format!("{DOWNLOADS}v0.3.0/Finny-Setup.exe");
        let release = parse_release(&json(&good)).unwrap();
        assert_eq!(release.version, Version(0, 3, 0));
        assert_eq!((release.url, release.sha256.as_str()), (good, "ab"));
        assert!(parse_release(&json("https://github.com/otro/finny/x.exe")).is_err());
        assert!(parse_release(r#"{"tag_name":"v0.3.0","assets":[]}"#).is_err());
        assert!(parse_release("no es json").is_err());
    }
}
