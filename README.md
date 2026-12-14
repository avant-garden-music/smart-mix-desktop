# Smart Mix

**Análisis armónico profesional para DJs.** Aplicación de escritorio nativa en
Rust (Windows primero, macOS/Linux preparados) del universo
[Avant Garden](https://github.com/avant-garden-music) — motor de análisis
[harmonic-engine](https://github.com/ImSeenOne/harmonic-engine) portado a Rust
nativo con paridad numérica verificada.

## ⬇️ Descargas

| Plataforma | Instalador | Estado |
|---|---|---|
| **Windows 10/11 x64** | [SmartMix-0.2.1-win64.msi](https://github.com/avant-garden-music/smart-mix-desktop/releases/download/v0.2.1/SmartMix-0.2.1-win64.msi) — instalación por usuario, sin admin | ✅ probado en máquina real |
| **macOS** (Intel/Apple Silicon) | [smart-mix-macos.tar.gz](https://github.com/avant-garden-music/smart-mix-desktop/releases/download/v0.2.1/smart-mix-macos.tar.gz) — binario sin firmar: primer arranque con clic derecho → Abrir | ✅ compilado por CI (cada tag) |
| **Linux x64** | [smart-mix-linux-x64.tar.gz](https://github.com/avant-garden-music/smart-mix-desktop/releases/download/v0.2.1/smart-mix-linux-x64.tar.gz) — `tar -xzf && ./smart-mix` | ✅ compilado por CI (cada tag) |

El link de Windows descarga directo el MSI (no pasa por la página del release).
Todas las versiones: [releases](https://github.com/avant-garden-music/smart-mix-desktop/releases).

> Proyecto independiente. No afiliado a herramienta comercial de referencia, AlphaTheta, inMusic ni
> Serato. Las marcas se mencionan solo con fines descriptivos de
> interoperabilidad.

## Qué hace

- **Análisis musical completo**: tonalidad (Camelot, mapa rueda herramienta de referencia), BPM +
  beatgrid de periodo constante, energía global 1–10 y por segmentos, volumen
  RMS calibrado, LUFS (BS.1770-4), conteo de clips, waveform y cue points
  inteligentes (≤8, anclados a segmentos de energía).
- **Biblioteca SQLite** con búsqueda FTS5, filtros, ordenación, playlists
  manuales e inteligentes, detección de duplicados y compatibilidad armónica
  ("Compatible con 8A").
- **Reproducción** con 2 decks (A/B), pitch tipo vinilo, seek por waveform,
  cues reproducibles — el audio nunca bloquea el análisis ni la UI.
- **Exportación**: Traktor NML, Rekordbox XML, Serato crates (_Serato_/Subcrates),
  Engine DJ (EngineLibrary), CSV estilo herramienta de referencia, M3U y escritura de tags ID3
  (con vista previa; nunca sin consentimiento explícito).
- **7 idiomas** (en/es/fr/de/it/pt/nl) con cascada idioma→inglés→clave.

## Métricas del motor (port Rust vs prototipo Python validado contra herramienta de referencia)

| Analizador | Referencia Python (vs DB herramienta de referencia) | Estado Rust |
|---|---|---|
| Tonalidad | 88.7% exacta vs etiquetas de tienda (GT 737 pistas, CV honesta) | port completo + clasificador lineal propio (112→24) |
| BPM/beatgrid | 100% < 0.3 BPM (114/114), fase 0.3 ms | port completo (mismo pipeline) |
| Energía | MAE 0.479 (±1 = 98.2%) | port completo + ONNX global/segmento |
| Volumen/LUFS | LUFS MAE 0.040 LU; vol MAE 0.215 dB | port completo (histograma calibrado +1.801 dB, biquads time-domain) |
| Cue points | regla empírica 5843 cues [APROX] | port de la regla (recorte exacto a 8 del cloud: UNKNOWN) |

Velocidad: **~100× el prototipo Python** (110 ms por pista normal en un solo
hilo; 693/693 pistas reales analizadas sin errores en el corpus de prueba).

## Desarrollo

**Requisitos**: Rust stable (1.85+; CI usa 1.85 en macOS por objc2), `cargo`.
Opcional para el MSI en Windows: `cargo install cargo-wix` + WiX v3 portable
en `%LOCALAPPDATA%\wix314`.

```bash
git clone https://github.com/avant-garden-music/smart-mix-desktop
cd smart-mix-desktop
cargo build --release -p sm-app   # target/release/smart-mix(.exe)
cargo test --workspace            # 369 tests
cargo run -p sm-core --release --example analyze_file -- "pista.mp3"   # motor standalone
bash scripts/build-msi.sh          # Windows: genera target/wix/SmartMix-<ver>-win64.msi
```

**Corrida E2E con biblioteca real** (exporta los 6 formatos desde tu BD y valida
conteos — el mismo gate que usamos antes de cada release):

```bash
cargo run -p sm-app --release --example export_all -- "C:/salida"
```

**Hooks de QA** (variables de entorno, útiles para capturas/CI):

| Variable | Efecto |
|---|---|
| `SM_PLAY=1` | auto-carga una pista al abrir (capturas sin clics) |
| `SM_ANALYZE=N` | lanza el análisis de N pistas al abrir |
| `SM_TAG_DRAWER=1` | abre el editor de tags al inicio |
| `SM_COMPAT=7B` / `SM_SELECT=<id>` | estado de rueda/selección fijado para captura |
| `SM_USB_SCAN=1` | log verbose del escaneo de unidades |

**Datos del usuario** (no viajan en el repo):
`%LOCALAPPDATA%\smart-mix\library.db` (SQLite; FTS5 habilitado). El cerrojo de
higiene del CI rompe el build si entran referencias a vendors de referencia.

Estructura (workspace, 8 crates):

```
crates/sm-model     tipos de dominio + Camelot (sin deps de I/O)
crates/sm-core      motor DSP (key/beats/energy/volume/cues) + modelos
crates/sm-db        SQLite (FTS5, playlists, duplicados, settings)
crates/sm-library   escaneo, tags (lofty), M3U, dedupe
crates/sm-audio     reproducción (cpal, 2 decks, pitch vinilo)
crates/sm-export    Traktor/Rekordbox/Serato/Engine DJ/CSV/M3U/ID3
crates/sm-i18n      7 idiomas embebidos
crates/sm-app       UI egui/eframe (wgpu) — tabla virtualizada 30k+
models/             ONNX propios + key_linear.json (pesos extraídos)
```

Ver [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md),
[docs/PROVENANCE.md](docs/PROVENANCE.md) y
[docs/FEATURES.md](docs/FEATURES.md) (matriz de paridad).

## Plataformas

| Plataforma | Compila | Probado |
|---|---|---|
| Windows 10/11 x64 | ✅ | ✅ análisis real + UI + audio |
| macOS (Intel/AS) | ✅ CI | ⏳ no probado en esta máquina |
| Linux x64 | ✅ CI | ⏳ no probado en esta máquina |

## Estado de interoperabilidad — qué está probado y qué falta

Cada export pasa tests de formato + una corrida E2E con biblioteca real (691 pistas,
6 salidas, conteos verificados). Lo que **no** está probado aún contra las apps reales:

| Destino | Formato validado | Import en la app real |
|---|---|---|
| Rekordbox XML | ✅ 691/691 pistas, XML bien formado | ⏳ pendiente de validación en vivo |
| Traktor NML | ✅ 691/691 entradas | ⏳ sin Traktor instalado — solo formato |
| Engine DJ | ✅ 691/691 en EngineLibrary m.db | ⏳ verificación en curso |
| Serato crates | ✅ 691/691 rutas en crate | ⏳ sin Serato instalado — solo formato |
| CSV / M3U / tags ID3 | ✅ 691/691 | ✅ |

Si usas Rekordbox, Traktor, Engine DJ o Serato y algo no importa bien,
**[abre un issue](https://github.com/avant-garden-music/smart-mix-desktop/issues)** con el
archivo de export y el nombre de la app: es la forma más rápida de mejorar la
interoperabilidad. Las solicitudes de mejoras también van por issues.

## Licencia

Apache-2.0 — © 2026 Avant Garden Music. Los modelos ONNX y pesos incluidos fueron
entrenados por el proyecto harmonic-engine con etiquetas de tienda de música
electrónica.
