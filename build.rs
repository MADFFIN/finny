//! Mete en el `.exe` el icono y los datos que enseña Windows en Propiedades.
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=finny.ico");
    winresource::WindowsResource::new()
        .set_icon("finny.ico")
        .set("ProductName", "Finny")
        .set("FileDescription", "Finny")
        .set("CompanyName", "M4DFFIN")
        .set("LegalCopyright", "M4DFFIN")
        .compile()
}
