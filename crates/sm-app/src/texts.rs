//! Textos de la interfaz (es/en) con cascada es → en → clave.
//! El resto de idiomas del universo Smart Mix (fr/de/it/pt/nl) vive en
//! sm-i18n con las claves compartidas del toolkit (USB/equipos).

pub fn t(lang: &str, key: &str) -> String {
    if lang.starts_with("es") {
        return es(key);
    }
    en(key, es(key))
}

fn en(key: &str, fallback: String) -> String {
    match key {
        "menu.file" => "File".into(),
        "top.import" => "IMPORT +".into(),
        "top.analyze" => "ANALYZE".into(),
        "top.wheel" => "CAMELOT".into(),
        "top.tags" => "TAGS".into(),
        "top.reanalyze_all" => "REANALYZE LIBRARY".into(),
        "top.more" => "More".into(),
        "menu.view" => "View".into(),
        "menu.import_folder" => "Import folder…".into(),
        "menu.analyze_pending" => "Analyze pending".into(),
        "menu.reanalyze" => "Re-analyze selected".into(),
        "menu.export" => "Export…".into(),
        "menu.prefs" => "Preferences…".into(),
        "menu.about" => "About".into(),
        "menu.reset_analysis_dev" => "Reset analysis (dev)".into(),
        "menu.wheel" => "Harmonic wheel".into(),
        "wheel.title" => "HARMONIC WHEEL".into(),
        "menu.tageditor" => "Tag editor…".into(),
        "menu.settings" => "Settings".into(),
        "menu.detail" => "Track Detail…".into(),
        "toolbar.search" => "Search title, artist, album…".into(),
        "win.close" => "Close".into(),
        "side.collections" => "COLLECTIONS".into(),
        "side.playlists" => "PLAYLISTS".into(),
        "col.all" => "All tracks".into(),
        "col.unanalyzed" => "Unanalyzed".into(),
        "col.duplicates" => "Duplicates".into(),
        "col.title" => "TITLE".into(),
        "col.artist" => "ARTIST".into(),
        "col.album" => "ALBUM".into(),
        "col.key" => "KEY".into(),
        "col.bpm" => "BPM".into(),
        "col.energy" => "ENERGY".into(),
        "col.rating" => "RATING".into(),
        "col.time" => "TIME".into(),
        "detail.cues" => "CUE POINTS".into(),
        "detail.fix" => "CORRECTIONS".into(),
        "detail.apply" => "Apply".into(),
        "detail.add_cue" => "+ Add cue at playhead".into(),
        "detail.add_to_playlist" => "Add to playlist…".into(),
        "detail.show_compatible" => "Show compatible".into(),
        "playlist.new" => "New playlist".into(),
        "playlist.clear" => "← All tracks".into(),
        "playlist.sub" => "New sub-playlist…".into(),
        "playlist.sub_hint" => "Inside:".into(),
        "playlist.toggle" => "Collapse/expand".into(),
        "playlist.emoji" => "Insert emoji:".into(),
        "playlist.order" => "MANUAL ORDER".into(),
        "playlist.order.title" => "Manual order".into(),
        "playlist.order.hint" => "Move tracks up or down — the order is saved instantly.".into(),
        "playlist.order.empty" => "Empty playlist: add tracks from the table.".into(),
        "playlist.up" => "Move up".into(),
        "playlist.down" => "Move down".into(),
        "prefs.title" => "Preferences".into(),
        "export.title" => "Export library".into(),
        "export.hint" => "Exports the CURRENT VIEW (filters applied).".into(),
        "prefs.theme_light" => "Light theme".into(),
        "export.dest" => "Destination:".into(),
        "export.dest.local" => "Local folder…".into(),
        "export.dest.refresh" => "Rescan drives".into(),
        "export.dest.scanning" => "Scanning drives…".into(),
        "export.dest.usb_note" => "Exports to".into(),
        "export.run.usb" => "Export to USB".into(),
        "export.warn.fat32" => {
            "FAT32 warning: {path} - name longer than 31 characters may not display on DJ gear"
                .into()
        }
        // ---- Studio view (GPT kit) ----
        "studio.ready" => "Ready".into(),
        "studio.queue" => "Queue".into(),
        "studio.analyzing" => "ANALYSIS".into(),
        "studio.analyzing_now" => "Analyzing: {track}".into(),
        "studio.cancel_analysis" => "CANCEL".into(),
        "studio.cancel" => "Cancel".into(),
        "studio.import" => "Import".into(),
        "studio.analyze" => "Analyze".into(),
        "studio.tools" => "Library tools".into(),
        "studio.library" => "LIBRARY".into(),
        "studio.no_playlists" => "No playlists".into(),
        "studio.devices" => "DEVICES".into(),
        "studio.refresh_devices" => "Refresh devices".into(),
        "studio.no_devices" => "No devices".into(),
        "studio.connect" => "Plug in a drive".into(),
        "studio.wheel_hover" => "Show tracks compatible with {k}".into(),
        "studio.no_track" => "No track loaded".into(),
        "studio.clips" => "{n} clips".into(),
        "studio.key" => "KEY".into(),
        "studio.energy" => "ENERGY".into(),
        "studio.export_track" => "Export track".into(),
        "studio.export" => "Export".into(),
        "studio.track_actions" => "Loaded-track actions".into(),
        "studio.prev_cue" => "Previous cue".into(),
        "studio.next_cue" => "Next cue".into(),
        "studio.play" => "Play".into(),
        "studio.pause" => "Pause".into(),
        "studio.cue_hover" => "Cue {label} · {time}".into(),
        "studio.volume" => "Volume".into(),
        "studio.pitch_hover" => "Pitch & playback".into(),
        "studio.tag_editor" => "Tag editor".into(),
        "studio.title" => "Title".into(),
        "studio.artist" => "Artist".into(),
        "studio.key_short" => "Key".into(),
        "studio.bpm_short" => "BPM".into(),
        "studio.energy_short" => "Energy".into(),
        "studio.rating" => "Rating".into(),
        "studio.duration" => "Duration".into(),
        "studio.sort_hint" => "Click to sort".into(),
        "studio.select_visible" => "Select visible tracks".into(),
        "studio.select_track" => "Select {title}".into(),
        "studio.selected_n" => "{n} tracks selected".into(),
        "studio.to_playlist" => "To playlist".into(),
        "studio.track_actions_row" => "Track actions".into(),
        "studio.view_footer" => "{n} tracks in this view · {m} in library".into(),
        // Regla del dueño: UN solo reproductor — sin "Deck {deck}" visible.
        "studio.loaded_deck" => "Loaded in the player".into(),
        "studio.empty_analyzed" => "Everything is analyzed".into(),
        "studio.empty_playlist" => "This playlist is empty".into(),
        "studio.empty" => "No tracks in this view".into(),
        "studio.empty_compat" => "Try another harmonic reference.".into(),
        "studio.empty_hint" => "Pick another collection or import tracks.".into(),
        "studio.pop_library" => "Library".into(),
        "studio.pop_analysis" => "Analysis detail".into(),
        "studio.pop_pitch" => "Playback".into(),
        "studio.pop_playlist" => "Add to playlist".into(),
        "studio.pop_track" => "Track actions".into(),
        "studio.reanalyze_all" => "Reanalyze all".into(),
        "studio.export_library" => "Export library".into(),
        "studio.view_duplicates" => "View duplicates".into(),
        "studio.edit_tags" => "Edit tags".into(),
        "studio.reanalyze" => "Reanalyze".into(),
        "studio.edit_cues" => "Edit cues".into(),
        "studio.add_cue" => "Add cue".into(),
        "studio.confidence" => "Confidence".into(),
        "studio.bpm_analyzed" => "Analyzed BPM".into(),
        "studio.sonority" => "Integrated loudness".into(),
        "studio.clips_detected" => "Clips detected".into(),
        "studio.format" => "Format".into(),
        "studio.pitch" => "Pitch".into(),
        "studio.range" => "Range".into(),
        "studio.range_wide_hover" => "Wide range defined by the existing player".into(),
        "studio.reset_pitch" => "Reset pitch".into(),
        "studio.field_key" => "Key".into(),
        "studio.multivalued" => "Multiple values / unchanged".into(),
        "studio.bpm_hint" => "Unchanged".into(),
        "studio.rating_none" => "Unrated".into(),
        "studio.details_multi" => "Only modified fields are applied.".into(),
        "studio.details_meta" => "Selected-track metadata".into(),
        "studio.close_editor" => "Close editor".into(),
        "studio.err_title" => "Write a track title.".into(),
        "studio.err_bpm" => "Enter a valid BPM.".into(),
        "studio.err_bpm_finite" => "Enter a positive, finite BPM.".into(),
        "studio.energy_ro" => {
            "Energy is set by analysis (re-analyze the track to change it).".into()
        }
        "studio.playlist_name" => "Name".into(),
        "studio.playlist_hint" => "Playlist name".into(),
        "studio.create_playlist" => "Create playlist".into(),
        "studio.rating_hover" => "Rating of {title}: {r} of 5. Change rating.".into(),
        "studio.n_tracks" => "{n} tracks selected".into(),
        // ---- menú contextual de fila (click derecho) ----
        "ctx.load" => "Load track".into(),
        "ctx.preview" => "Preview".into(),
        "ctx.filter_compatible" => "Filter compatible".into(),
        "ctx.energy" => "Edit energy…".into(),
        "ctx.rating" => "Set rating…".into(),
        "ctx.reveal" => "Reveal in Explorer".into(),
        "ctx.copy_title" => "Copy title".into(),
        "ctx.copy_artist" => "Copy artist".into(),
        "ctx.copy_path" => "Copy path".into(),
        "ctx.remove" => "Remove from library…".into(),
        "ctx.export_queue" => "Add to export queue".into(),
        // Regla del dueño: la píldora del transporte anuncia el REPRODUCTOR
        // (antes "DECK A" via format! dinámico), nunca "Deck".
        "studio.player_pill" => "PLAYER".into(),
        "studio.deck_hover" => "Player {deck}".into(),
        "menu.rename_playlist" => "Rename…".into(),
        "menu.delete_playlist" => "Delete".into(),
        "usb.backup" => "Verified backup…".into(),
        "usb.safe_format" => "Safe Format (backup → FAT32 → restore)…".into(),
        _ => fallback,
    }
}

fn es(key: &str) -> String {
    match key {
        "menu.file" => "Archivo".into(),
        "top.import" => "IMPORTAR +".into(),
        "top.analyze" => "ANALIZAR".into(),
        "top.wheel" => "CAMELOT".into(),
        "top.tags" => "TAGS".into(),
        "top.reanalyze_all" => "REANALIZAR BIBLIOTECA".into(),
        "top.more" => "Más".into(),
        "menu.view" => "Ver".into(),
        "menu.import_folder" => "Importar carpeta…".into(),
        "menu.analyze_pending" => "Analizar pendientes".into(),
        "menu.reanalyze" => "Re-analizar selección".into(),
        "menu.export" => "Exportar…".into(),
        "menu.detail" => "Track Detail…".into(),
        "menu.prefs" => "Preferencias…".into(),
        "menu.about" => "Acerca de".into(),
        "menu.reset_analysis_dev" => "Reiniciar análisis (dev)".into(),
        "menu.wheel" => "Rueda armónica".into(),
        "wheel.title" => "RUEDA ARMÓNICA".into(),
        "menu.tageditor" => "Tag editor…".into(),
        "menu.settings" => "Ajustes".into(),
        "toolbar.search" => "Buscar título, artista, álbum…".into(),
        "win.close" => "Cerrar".into(),
        "side.collections" => "COLECCIONES".into(),
        "side.playlists" => "PLAYLISTS".into(),
        "col.all" => "Todas las pistas".into(),
        "col.unanalyzed" => "Sin analizar".into(),
        "col.duplicates" => "Duplicados".into(),
        "col.title" => "TÍTULO".into(),
        "col.artist" => "ARTISTA".into(),
        "col.album" => "ÁLBUM".into(),
        "col.key" => "KEY".into(),
        "col.bpm" => "BPM".into(),
        "col.energy" => "ENERGÍA".into(),
        "col.rating" => "RATING".into(),
        "col.time" => "DUR".into(),
        "detail.cues" => "CUE POINTS".into(),
        "detail.fix" => "CORRECCIONES".into(),
        "detail.apply" => "Aplicar".into(),
        "detail.add_cue" => "+ Añadir cue en el playhead".into(),
        "detail.add_to_playlist" => "Añadir a playlist…".into(),
        "detail.show_compatible" => "Ver compatibles".into(),
        "playlist.new" => "Nueva playlist".into(),
        "playlist.clear" => "← Todas las pistas".into(),
        "playlist.sub" => "Nueva sub-playlist…".into(),
        "playlist.sub_hint" => "Dentro de:".into(),
        "playlist.toggle" => "Plegar/desplegar".into(),
        "playlist.emoji" => "Insertar emoji:".into(),
        "playlist.order" => "ORDEN MANUAL".into(),
        "playlist.order.title" => "Orden manual".into(),
        "playlist.order.hint" => "Sube o baja pistas — el orden se guarda al instante.".into(),
        "playlist.order.empty" => "Playlist vacía: añade pistas desde la tabla.".into(),
        "playlist.up" => "Subir".into(),
        "playlist.down" => "Bajar".into(),
        "prefs.title" => "Preferencias".into(),
        "export.title" => "Exportar biblioteca".into(),
        "export.hint" => "Exporta la VISTA ACTUAL (con filtros aplicados).".into(),
        "prefs.theme_light" => "Tema claro".into(),
        "export.dest" => "Destino:".into(),
        "export.dest.local" => "Carpeta local…".into(),
        "export.dest.refresh" => "Buscar unidades".into(),
        "export.dest.scanning" => "Buscando unidades…".into(),
        "export.dest.usb_note" => "Exporta a".into(),
        "export.run.usb" => "Exportar a USB".into(),
        "export.warn.fat32" => {
            "AVISO FAT32: {path} - el nombre excede 31 caracteres y puede no verse en equipos DJ"
                .into()
        }
        // ---- vista Studio (kit GPT) ----
        "studio.ready" => "Listo".into(),
        "studio.queue" => "Cola".into(),
        "studio.analyzing" => "ANÁLISIS".into(),
        "studio.analyzing_now" => "Analizando: {track}".into(),
        "studio.cancel_analysis" => "CANCELAR".into(),
        "studio.cancel" => "Cancelar".into(),
        "studio.import" => "Importar".into(),
        "studio.analyze" => "Analizar".into(),
        "studio.tools" => "Herramientas de biblioteca".into(),
        "studio.library" => "BIBLIOTECA".into(),
        "studio.no_playlists" => "Sin playlists".into(),
        "studio.devices" => "DISPOSITIVOS".into(),
        "studio.refresh_devices" => "Actualizar dispositivos".into(),
        "studio.no_devices" => "Sin dispositivos".into(),
        "studio.connect" => "Conecta una unidad".into(),
        "studio.wheel_hover" => "Mostrar compatibles con {k}".into(),
        "studio.no_track" => "Sin pista cargada".into(),
        "studio.clips" => "{n} clips".into(),
        "studio.key" => "TONALIDAD".into(),
        "studio.energy" => "ENERGÍA".into(),
        "studio.export_track" => "Exportar track".into(),
        "studio.export" => "Exportar".into(),
        "studio.track_actions" => "Acciones del track cargado".into(),
        "studio.prev_cue" => "Cue anterior".into(),
        "studio.next_cue" => "Cue siguiente".into(),
        "studio.play" => "Reproducir".into(),
        "studio.pause" => "Pausar".into(),
        "studio.cue_hover" => "Cue {label} · {time}".into(),
        "studio.volume" => "Volumen".into(),
        "studio.pitch_hover" => "Pitch y reproducción".into(),
        "studio.tag_editor" => "Editor de tags".into(),
        "studio.title" => "Título".into(),
        "studio.artist" => "Artista".into(),
        "studio.key_short" => "Key".into(),
        "studio.bpm_short" => "BPM".into(),
        "studio.energy_short" => "Energía".into(),
        "studio.rating" => "Rating".into(),
        // fix table-rb: header COMPLETO sin abreviar (antes "Dur.") — el
        // mínimo de la columna se mide contra esta palabra completa.
        "studio.duration" => "Duración".into(),
        "studio.sort_hint" => "Clic para ordenar".into(),
        "studio.select_visible" => "Seleccionar pistas visibles".into(),
        "studio.select_track" => "Seleccionar {title}".into(),
        "studio.selected_n" => "{n} pistas seleccionadas".into(),
        "studio.to_playlist" => "A playlist".into(),
        "studio.track_actions_row" => "Acciones de la pista".into(),
        "studio.view_footer" => "{n} pistas en esta vista · {m} en biblioteca".into(),
        // Regla del dueño: UN solo reproductor — sin "Deck {deck}" visible.
        "studio.loaded_deck" => "Cargada en el reproductor".into(),
        "studio.empty_analyzed" => "Todo está analizado".into(),
        "studio.empty_playlist" => "Esta playlist está vacía".into(),
        "studio.empty" => "Sin pistas en esta vista".into(),
        "studio.empty_compat" => "Prueba otra referencia armónica.".into(),
        "studio.empty_hint" => "Selecciona otra colección o importa pistas.".into(),
        "studio.pop_library" => "Biblioteca".into(),
        "studio.pop_analysis" => "Detalle del análisis".into(),
        "studio.pop_pitch" => "Reproducción".into(),
        "studio.pop_playlist" => "Agregar a playlist".into(),
        "studio.pop_track" => "Acciones del track".into(),
        "studio.reanalyze_all" => "Reanalizar todo".into(),
        "studio.export_library" => "Exportar biblioteca".into(),
        "studio.view_duplicates" => "Ver duplicados".into(),
        "studio.edit_tags" => "Editar tags".into(),
        "studio.reanalyze" => "Reanalizar".into(),
        "studio.edit_cues" => "Editar cues".into(),
        "studio.add_cue" => "Añadir cue".into(),
        "studio.confidence" => "Confianza".into(),
        "studio.bpm_analyzed" => "BPM analizado".into(),
        "studio.sonority" => "Sonoridad integrada".into(),
        "studio.clips_detected" => "Clips detectados".into(),
        "studio.format" => "Formato".into(),
        "studio.pitch" => "Pitch".into(),
        "studio.range" => "Rango".into(),
        "studio.range_wide_hover" => "Rango amplio definido por el reproductor existente".into(),
        "studio.reset_pitch" => "Restablecer pitch".into(),
        "studio.field_key" => "Tonalidad".into(),
        "studio.multivalued" => "Valores múltiples / sin cambio".into(),
        "studio.bpm_hint" => "Sin cambio".into(),
        "studio.rating_none" => "Sin valorar".into(),
        "studio.details_multi" => "Se aplican solamente los campos modificados.".into(),
        "studio.details_meta" => "Metadatos de la pista seleccionada".into(),
        "studio.close_editor" => "Cerrar editor".into(),
        "studio.err_title" => "Escribe un título para la pista.".into(),
        "studio.err_bpm" => "Escribe un BPM válido.".into(),
        "studio.err_bpm_finite" => "Escribe un BPM positivo y finito.".into(),
        "studio.energy_ro" => {
            "La energía la fija el análisis (re-analiza la pista para cambiarla).".into()
        }
        "studio.playlist_name" => "Nombre".into(),
        "studio.playlist_hint" => "Nombre de la playlist".into(),
        "studio.create_playlist" => "Crear playlist".into(),
        "studio.rating_hover" => "Valoración de {title}: {r} de 5. Cambiar valoración.".into(),
        "studio.n_tracks" => "{n} pistas seleccionadas".into(),
        // ---- menú contextual de fila (click derecho) ----
        "ctx.load" => "Cargar pista".into(),
        "ctx.preview" => "Preview".into(),
        "ctx.filter_compatible" => "Filtrar compatibles".into(),
        "ctx.energy" => "Editar energía…".into(),
        "ctx.rating" => "Valoración…".into(),
        "ctx.reveal" => "Revelar en Explorer".into(),
        "ctx.copy_title" => "Copiar título".into(),
        "ctx.copy_artist" => "Copiar artista".into(),
        "ctx.copy_path" => "Copiar ruta".into(),
        "ctx.remove" => "Quitar de la biblioteca…".into(),
        "ctx.export_queue" => "Añadir a cola de export".into(),
        // Regla del dueño: la píldora del transporte anuncia el REPRODUCTOR
        // (antes "DECK A" via format! dinámico), nunca "Deck".
        "studio.player_pill" => "REPRODUCTOR".into(),
        "studio.deck_hover" => "Reproductor {deck}".into(),
        "menu.rename_playlist" => "Renombrar…".into(),
        "menu.delete_playlist" => "Eliminar".into(),
        "usb.backup" => "Copia de seguridad verificada…".into(),
        "usb.safe_format" => "Safe Format (backup → FAT32 → restore)…".into(),
        _ => key.to_string(),
    }
}

#[cfg(test)]
mod tests {
    /// Las claves nuevas FALLAN EN SILENCIO (cascada es→en→clave devuelve la
    /// propia clave): este test obliga a que la inserción exista en AMBOS
    /// idiomas antes de que el tooltip llegue a producción.
    #[test]
    fn studio_sort_hint_exists_in_both_languages() {
        assert_eq!(super::t("es", "studio.sort_hint"), "Clic para ordenar");
        assert_eq!(super::t("en", "studio.sort_hint"), "Click to sort");
        // y para cualquier otro idioma cae al bloque en
        assert_eq!(super::t("fr", "studio.sort_hint"), "Click to sort");
    }

    /// analyze-live: el status bar rotativo muestra la pista en análisis con
    /// esta clave — si falta en algún idioma se pintaría la clave cruda.
    #[test]
    fn studio_analyzing_now_exists_in_both_languages() {
        assert_eq!(
            super::t("es", "studio.analyzing_now"),
            "Analizando: {track}"
        );
        assert_eq!(super::t("en", "studio.analyzing_now"), "Analyzing: {track}");
        assert_eq!(super::t("fr", "studio.analyzing_now"), "Analyzing: {track}");
    }

    /// fix table-rb: el header de Duración va COMPLETO, sin abreviar (antes
    /// "Dur."/"Len."). El mínimo de la columna de la tabla se mide contra
    /// estas palabras — abreviar de vuelta rompería el contrato del ancho.
    #[test]
    fn studio_duration_header_is_the_full_word_in_both_languages() {
        assert_eq!(super::t("es", "studio.duration"), "Duración");
        assert_eq!(super::t("en", "studio.duration"), "Duration");
        // otros idiomas caen al bloque en
        assert_eq!(super::t("fr", "studio.duration"), "Duration");
    }

    /// Cierre (botón cancelar): la clave existía USADA en el drawer del
    /// studio pero no definida — la cascada pintaba "studio.cancel" crudo.
    /// Este test obliga a que exista en AMBOS idiomas antes de producción.
    #[test]
    fn studio_cancel_exists_in_both_languages() {
        assert_eq!(super::t("es", "studio.cancel"), "Cancelar");
        assert_eq!(super::t("en", "studio.cancel"), "Cancel");
        assert_eq!(super::t("fr", "studio.cancel"), "Cancel");
    }

    /// Title bar propia: tooltip del botón close de la ventana.
    #[test]
    fn win_close_exists_in_both_languages() {
        assert_eq!(super::t("es", "win.close"), "Cerrar");
        assert_eq!(super::t("en", "win.close"), "Close");
        assert_eq!(super::t("fr", "win.close"), "Close");
    }

    /// fix(app) 3/4: el dropdown "Compatible con" del appbar se RETIRA
    /// (redundante con la rueda Camelot del sidebar). Sus claves i18n deben
    /// desaparecer para no dejar texto huérfano: la cascada es→en→clave
    /// devuelve la CLAVE cruda cuando ya no existe.
    #[test]
    fn compat_dropdown_keys_are_gone() {
        assert_eq!(super::t("es", "toolbar.compat"), "toolbar.compat");
        assert_eq!(super::t("en", "toolbar.compat"), "toolbar.compat");
        assert_eq!(super::t("es", "studio.all_keys"), "studio.all_keys");
        assert_eq!(super::t("en", "studio.all_keys"), "studio.all_keys");
    }

    /// Menú contextual de fila: todas las claves nuevas del menú deben
    /// existir en es y en en (la cascada es→en→clave devuelve la CLAVE
    /// cruda cuando falta — en producción se pintaría "ctx.load").
    #[test]
    fn context_menu_keys_exist_in_both_languages() {
        let cases = [
            ("ctx.load", "Cargar pista", "Load track"),
            ("ctx.preview", "Preview", "Preview"),
            (
                "ctx.filter_compatible",
                "Filtrar compatibles",
                "Filter compatible",
            ),
            ("ctx.energy", "Editar energía…", "Edit energy…"),
            ("ctx.rating", "Valoración…", "Set rating…"),
            ("ctx.reveal", "Revelar en Explorer", "Reveal in Explorer"),
            ("ctx.copy_title", "Copiar título", "Copy title"),
            ("ctx.copy_artist", "Copiar artista", "Copy artist"),
            ("ctx.copy_path", "Copiar ruta", "Copy path"),
            (
                "ctx.remove",
                "Quitar de la biblioteca…",
                "Remove from library…",
            ),
            (
                "ctx.export_queue",
                "Añadir a cola de export",
                "Add to export queue",
            ),
        ];
        for (key, es, en) in cases {
            assert_eq!(super::t("es", key), es, "es falta o difiere: {key}");
            assert_eq!(super::t("en", key), en, "en falta o difiere: {key}");
            assert_eq!(super::t("fr", key), en, "fr debe caer al bloque en: {key}");
        }
    }

    /// REGLA DEL DUEÑO: solo hay UN reproductor — "Deck A" está PROHIBIDO
    /// en cualquier string visible. `studio.loaded_deck` era el último
    /// rastro legado; este test barre que ningún idioma lo diga.
    #[test]
    fn no_visible_string_mentions_deck() {
        for lang in ["es", "en", "fr"] {
            let text = super::t(lang, "studio.loaded_deck");
            assert!(!text.contains("Deck"), "{lang} dice Deck: {text}");
            assert!(!text.is_empty(), "{lang}: la clave quedó vacía");
        }
    }

    /// Barrido final de la regla: la PÍLDORA del transporte decía "DECK A"
    /// (format! dinámico, invisible para grep de literales) y el tooltip de
    /// los botones A/B decía "Deck A". Ambos pasan a i18n SIN la palabra
    /// Deck — el transporte anuncia el reproductor y el tempo, nada más.
    #[test]
    fn transport_pill_and_deck_hover_never_say_deck() {
        for lang in ["es", "en", "fr"] {
            let pill = super::t(lang, "studio.player_pill");
            assert_eq!(
                pill,
                if lang == "es" {
                    "REPRODUCTOR"
                } else {
                    "PLAYER"
                }
            );
            assert!(!pill.to_uppercase().contains("DECK"), "{lang}: {pill}");
            let hover = super::t(lang, "studio.deck_hover");
            assert!(
                !hover.contains("Deck"),
                "{lang} dice Deck en el tooltip: {hover}"
            );
            assert!(
                hover.contains("{deck}"),
                "{lang}: el tooltip necesita el placeholder {{deck}}: {hover}"
            );
        }
    }
}
