//! Icono de marca de la ventana en runtime.
//!
//! eframe 0.27 instala el icono DEFAULT DE EGUI en la barra de tareas cuando
//! `ViewportBuilder::icon` es `None` (mecanismo `AppTitleIconSetter` de
//! epi_integration), y un .exe sin recurso RT_GROUP_ICON muestra el genérico
//! de Windows en el explorador. Este módulo alimenta `with_icon` con el PNG
//! oficial de 256px (assets/brand/app-icons) y `build.rs` embebe el .ico
//! multi-tamaño en el binario — ambos caminos apuntan a la MISMA marca.

use egui::IconData;

/// PNG oficial del símbolo Smart Mix a 256px (raster Penpot).
pub(crate) const ICON_PNG: &[u8] =
    include_bytes!("../../../assets/brand/app-icons/smart-mix-app-icon-256.png");

/// Ruta del .ico multi-tamaño que `build.rs` embebe como recurso del .exe.
#[cfg(test)]
pub(crate) const ICO_PATH: &str = "../../assets/brand/app-icons/smart-mix.ico";

/// Decodifica el PNG de marca → `IconData` para `ViewportBuilder::with_icon`.
///
/// `None` solo si el asset embebido está corrupto (no puede faltar: va
/// incluido en el binario con `include_bytes!`).
pub(crate) fn window_icon() -> Option<IconData> {
    let img = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    Some(IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_icon_decodes_the_brand_png_at_256() {
        let icon = window_icon().expect("icono decodificado");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    }

    #[test]
    fn window_icon_carries_the_lavender_brand_accent() {
        let icon = window_icon().expect("icono decodificado");
        // lavanda #DDC9FF = (221, 201, 255): la marca debe ser visible en el
        // icono, no un monocromo genérico.
        let has = icon.rgba.chunks_exact(4).any(|px| {
            (px[0] as i32 - 221).abs() <= 26
                && (px[1] as i32 - 201).abs() <= 26
                && (px[2] as i32 - 255).abs() <= 26
                && px[3] > 200
        });
        assert!(has, "ningún píxel lavanda #DDC9FF en el icono");
    }

    #[test]
    fn exe_icon_resource_is_a_multisize_windows_ico() {
        // Contrato del INPUT de build.rs (recurso embebido en el .exe).
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(ICO_PATH);
        let data = std::fs::read(&path).expect("smart-mix.ico presente en el repo");
        assert!(data.len() > 6, "ico vacío");
        assert_eq!(&data[0..2], &[0, 0], "reserved=0");
        assert_eq!(&data[2..4], &[1, 0], "type=1 (icono)");
        let count = u16::from_le_bytes([data[4], data[5]]) as usize;
        assert!(count >= 5, "ICO multi-tamaño, hay {count}");
        let mut sizes = Vec::new();
        for i in 0..count {
            let w = data[6 + i * 16];
            sizes.push(if w == 0 { 256 } else { w as u32 });
        }
        assert!(sizes.contains(&16), "falta 16px (taskbar): {sizes:?}");
        assert!(sizes.contains(&256), "falta 256px (explorer): {sizes:?}");
    }
}
