//! Lo que cambia cuando Finny viene de la Microsoft Store: la carpeta del programa es de solo
//! lectura, así que lo que recuerda va a la carpeta privada que le da Windows.
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};
use windows::{
    Storage::ApplicationData,
    Win32::{
        Foundation::APPMODEL_ERROR_NO_PACKAGE, Storage::Packaging::Appx::GetCurrentPackageFullName,
    },
};

/// Si es la copia de la tienda y no la del instalador o el ZIP.
pub fn is_packaged() -> bool {
    unsafe { GetCurrentPackageFullName(&mut 0, None) != APPMODEL_ERROR_NO_PACKAGE }
}

/// La carpeta privada, con el `finny.toml` del paquete ya copiado.
pub fn folder(program: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let folder = ApplicationData::Current()?.LocalFolder()?.Path()?;
    let folder = PathBuf::from(folder.to_os_string());
    prepare(program, &folder)?;
    Ok(folder)
}

/// Copia `finny.toml` solo la primera vez: al actualizar se conservan los cambios.
fn prepare(program: &Path, folder: &Path) -> std::io::Result<()> {
    let settings = folder.join("finny.toml");
    if !settings.exists() {
        // Se escribe en vez de copiarse, que arrastraría los permisos del original.
        fs::write(settings, fs::read(program.join("finny.toml"))?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_the_settings_only_once() {
        let root = std::env::temp_dir().join(format!("finny-paquete-{}", std::process::id()));
        let (program, folder) = (root.join("programa"), root.join("ajustes"));
        fs::create_dir_all(&program).unwrap();
        fs::create_dir_all(&folder).unwrap();
        fs::write(program.join("finny.toml"), "scale = 2").unwrap();
        prepare(&program, &folder).unwrap();
        let settings = folder.join("finny.toml");
        assert_eq!(fs::read_to_string(&settings).unwrap(), "scale = 2");
        fs::write(&settings, "scale = 3").unwrap();
        prepare(&program, &folder).unwrap();
        assert_eq!(fs::read_to_string(&settings).unwrap(), "scale = 3");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_loose_copy_is_not_packaged() {
        assert!(!is_packaged());
    }
}
