//! Empotra el icono de la marca en el .exe (recurso RT_GROUP_ICON).
//!
//! Sin esto el explorador/instalador muestra el icono genérico de Windows:
//! el recurso del binario es la fuente para taskbar-agrupación, atajos del
//! MSI y la vista previa del .exe. El icono RUNTIME de la ventana va aparte
//! (`src/icon.rs` → `ViewportBuilder::with_icon`, PNG 256px).

fn main() {
    let ico = "../../assets/brand/app-icons/smart-mix.ico";
    println!("cargo:rerun-if-changed={ico}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico);
        res.compile().expect("embeber smart-mix.ico en el .exe");
    }
}
