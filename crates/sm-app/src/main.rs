//! Smart Mix — punto de entrada.

mod app;
mod icon;
mod playlists;
mod rating;
mod studio;
mod studio_model;
mod studio_view;
mod tag_editor;
mod texts;
mod theme;
mod usb;
#[allow(dead_code)] // rueda del kit en studio_view; compatible_set sigue viva
mod wheel;
mod widgets;
mod worker;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .init();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1400.0, 960.0]) // alto del diseño Studio (la rueda del sidebar cabe entera)
        .with_min_inner_size([980.0, 640.0])
        .with_title("Smart Mix — Avant Garden Music")
        // title bar propia: sin borde nativo de Windows; min/max/close los
        // dibuja egui en el header (studio_view) y el resize por borde va
        // con ViewportCommand::BeginResize (egui 0.27 no lo trae undecorated).
        .with_decorations(false);
    // Icono de marca en la ventana/taskbar: sin esto eframe instala el icono
    // DEFAULT DE EGUI (AppTitleIconSetter lo pisa cada arranque).
    if let Some(icon) = icon::window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let opts = eframe::NativeOptions {
        viewport,
        // glow: wgpu 0.19 entra en pánico al redimensionar (Surface::configure con
        // tamaños corruptos bajo DPI fraccional); glow es igualmente acelerado y
        // estable en resize. Revisar al subir a egui 0.28+.
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Smart Mix",
        opts,
        Box::new(|cc| match app::SmartMixApp::new(cc) {
            Ok(a) => Box::new(a),
            Err(e) => {
                eprintln!("Error iniciando Smart Mix: {e:#}");
                std::process::exit(1);
            }
        }),
    )
}
