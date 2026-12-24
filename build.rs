//! Mete en el `.exe` las mascotas, el icono y los datos que enseña Windows en Propiedades.
use std::{env, fmt::Write, fs, io, path::Path};

fn main() -> io::Result<()> {
    embed_characters()?;
    println!("cargo:rerun-if-changed=finny.ico");
    winresource::WindowsResource::new()
        .set_icon("finny.ico")
        .set("ProductName", "Finny")
        .set("FileDescription", "Finny")
        .set("CompanyName", "M4DFFIN")
        .set("LegalCopyright", "M4DFFIN")
        .compile()
}

/// Escribe la lista que incluye `character.rs`: cada carpeta con el contenido de sus archivos.
fn embed_characters() -> io::Result<()> {
    println!("cargo:rerun-if-changed=characters");
    let mut code = String::from("&[\n");
    for dir in fs::read_dir(Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("characters"))?
    {
        let dir = dir?;
        if !dir.path().join("character.toml").is_file() {
            continue;
        }
        writeln!(code, "({:?}, &[", dir.file_name()).unwrap();
        for file in fs::read_dir(dir.path())? {
            let file = file?;
            writeln!(
                code,
                "({:?}, include_bytes!({:?})),",
                file.file_name(),
                file.path()
            )
            .unwrap();
        }
        code.push_str("]),\n");
    }
    code.push(']');
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("characters.rs"),
        code,
    )
}
