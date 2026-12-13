fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("PostFormateo.ico");
        res.set("ProductName", "LapiFormateo");
        res.set("FileDescription", "LapiFormateo - Utilidad portable para Windows");
        res.set("OriginalFilename", "LapiFormateo.exe");
        res.compile().expect("No se pudo compilar el recurso de icono de Windows");
    }
}
