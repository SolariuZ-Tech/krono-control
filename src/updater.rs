//! Actualización automática desde GitHub Releases: descarga el instalador
//! (el `*-setup.exe` de cargo-packager) y lo ejecuta.

use crate::model;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const REPO_OWNER: &str = "SolariuZ-Tech";
const REPO_NAME: &str = "krono-control";
// Sirve cualquier nombre que acabe así, p. ej. krono-control_1.2.1_x64-setup.exe
const INSTALLER_SUFFIX: &str = "-setup.exe";

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String },
    Downloading { version: String },
    Installed { version: String },
    Error(String),
}

static STATUS: OnceLock<Mutex<UpdateStatus>> = OnceLock::new();

fn cell() -> &'static Mutex<UpdateStatus> {
    STATUS.get_or_init(|| Mutex::new(UpdateStatus::Idle))
}

fn set(s: UpdateStatus) {
    *cell().lock().unwrap() = s;
}

pub fn status() -> UpdateStatus {
    cell().lock().unwrap().clone()
}

fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches('v').to_string()
}

fn installer_of(
    rel: &self_update::update::Release,
) -> Option<&self_update::update::ReleaseAsset> {
    rel.assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with(INSTALLER_SUFFIX))
}

fn fetch_releases() -> self_update::errors::Result<Vec<self_update::update::Release>> {
    self_update::backends::github::ReleaseList::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .build()
        .and_then(|b| b.fetch())
}

fn check_latest() -> UpdateStatus {
    let releases = match fetch_releases() {
        Ok(r) => r,
        Err(e) => return UpdateStatus::Error(format!("No se pudo consultar GitHub: {}", e)),
    };

    let Some(rel) = releases.first() else {
        return UpdateStatus::Error("No hay releases publicadas.".into());
    };

    let latest = normalize_version(&rel.version);

    match self_update::version::bump_is_greater(CURRENT_VERSION, &latest) {
        Ok(false) => UpdateStatus::UpToDate,
        Ok(true) => {
            if installer_of(rel).is_none() {
                return UpdateStatus::Error(
                    "La última release no incluye el instalador (-setup.exe).".into(),
                );
            }
            UpdateStatus::Available { version: latest }
        }
        Err(e) => UpdateStatus::Error(format!("Versión inválida: {}", e)),
    }
}

/// Lanza una comprobación en segundo plano. No bloquea la UI.
pub fn check_async() {
    {
        let mut st = cell().lock().unwrap();
        if matches!(
            *st,
            UpdateStatus::Checking | UpdateStatus::Downloading { .. }
        ) {
            return;
        }
        *st = UpdateStatus::Checking;
    }
    std::thread::spawn(|| {
        set(check_latest());
    });
}

/// Instalador ya descargado, pendiente de ejecutar
static INSTALLER: Mutex<Option<PathBuf>> = Mutex::new(None);

fn download_installer(version: &str) -> Result<PathBuf, String> {
    let releases = fetch_releases().map_err(|e| e.to_string())?;
    let asset = releases
        .iter()
        .find(|r| normalize_version(&r.version) == version)
        .and_then(installer_of)
        .ok_or("no se encontró el instalador en la release")?;

    let name = std::path::Path::new(&asset.name)
        .file_name()
        .ok_or("nombre de archivo no válido")?;
    let path = std::env::temp_dir().join(name);
    let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    self_update::Download::from_url(&asset.download_url)
        // la URL es de la API: sin esta cabecera devuelve JSON en vez del archivo
        .set_header(
            http::header::ACCEPT,
            http::HeaderValue::from_static("application/octet-stream"),
        )
        .download_to(&file)
        .map_err(|e| e.to_string())?;
    Ok(path)
}

/// Descarga el instalador de esa versión en segundo plano.
pub fn install_async(version: String) {
    {
        let mut st = cell().lock().unwrap();
        if matches!(*st, UpdateStatus::Downloading { .. }) {
            return;
        }
        *st = UpdateStatus::Downloading {
            version: version.clone(),
        };
    }
    std::thread::spawn(move || match download_installer(&version) {
        Ok(path) => {
            *INSTALLER.lock().unwrap() = Some(path);
            set(UpdateStatus::Installed { version });
        }
        Err(e) => set(UpdateStatus::Error(format!("Error al descargar: {}", e))),
    });
}

// ---------------------------------------------------------------------------
// Novedades: el texto de la release en GitHub, una sola vez tras actualizar
// ---------------------------------------------------------------------------

static NOTES: Mutex<Option<String>> = Mutex::new(None);

fn seen_path() -> PathBuf {
    model::data_path().with_file_name("krono_seen_version.txt")
}

pub fn mark_notes_seen() {
    let _ = std::fs::write(seen_path(), CURRENT_VERSION);
}

/// Si esta versión aún no se ha anunciado, descarga sus notas en segundo plano.
/// Sin conexión no se marca como vista: se reintenta en el siguiente arranque.
pub fn check_release_notes() {
    match std::fs::read_to_string(seen_path()) {
        Ok(v) if v.trim() == CURRENT_VERSION => return,
        // instalación nueva (sin datos todavía): no hay nada que anunciar
        Err(_) if !model::data_path().exists() => return mark_notes_seen(),
        _ => {}
    }
    std::thread::spawn(|| {
        let Ok(releases) = fetch_releases() else {
            return;
        };
        let body = releases
            .into_iter()
            .find(|r| normalize_version(&r.version) == CURRENT_VERSION)
            .and_then(|r| r.body);
        if let Some(text) = body.map(|b| plain_notes(&b)).filter(|t| !t.is_empty()) {
            *NOTES.lock().unwrap() = Some(text);
        }
    });
}

/// Devuelve las notas pendientes de mostrar (sólo una vez)
pub fn take_release_notes() -> Option<String> {
    NOTES.lock().unwrap().take()
}

/// Quita el Markdown básico de GitHub para mostrarlo como texto normal
fn plain_notes(md: &str) -> String {
    let lines: Vec<String> = md
        .lines()
        .map(|l| {
            let l = l.trim().replace("**", "").replace('`', "");
            if let Some(item) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
                format!("• {}", item)
            } else if l.starts_with('#') {
                l.trim_start_matches('#').trim_start().to_string()
            } else {
                l
            }
        })
        .collect();
    lines.join("\n").trim().to_string()
}

/// Ejecuta el instalador descargado y cierra la app.
/// `/P`: sólo muestra la barra de progreso. `/R`: vuelve a abrir la app al terminar.
pub fn restart_now() {
    let Some(path) = INSTALLER.lock().unwrap().clone() else {
        return;
    };
    match std::process::Command::new(path).args(["/P", "/R"]).spawn() {
        Ok(_) => std::process::exit(0),
        // si no arranca, la app sigue abierta y muestra el motivo
        Err(e) => set(UpdateStatus::Error(format!(
            "No se pudo abrir el instalador: {}",
            e
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_to_plain() {
        let md = "## Nuevo\r\n- **Calendario** por `año`\r\n";
        assert_eq!(plain_notes(md), "Nuevo\n• Calendario por año");
    }
}