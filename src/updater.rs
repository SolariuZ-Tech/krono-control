//! Actualización automática desde GitHub Releases.

use crate::model;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const REPO_OWNER: &str = "SolariuZ-Tech";
const REPO_NAME: &str = "krono-control";
const BIN_NAME: &str = "krono-control"; // sin .exe: self_update añade EXE_SUFFIX
const ASSET_NAME: &str = "krono-control.exe"; // archivo que se sube a cada release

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

fn asset_present(rel: &self_update::update::Release) -> bool {
    rel.assets.iter().any(|a| a.name == ASSET_NAME)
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
            if !asset_present(rel) {
                return UpdateStatus::Error(
                    "La última release no incluye el ejecutable krono-control.exe.".into(),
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

/// Descarga e instala la última release en segundo plano.
pub fn install_async(version: String) {
    {
        let mut st = cell().lock().unwrap();
        if matches!(*st, UpdateStatus::Downloading { .. }) {
            return;
        }
        *st = UpdateStatus::Downloading { version };
    }
    std::thread::spawn(|| {
        let res = self_update::backends::github::Update::configure()
            .repo_owner(REPO_OWNER)
            .repo_name(REPO_NAME)
            .bin_name(BIN_NAME)
            // sin esto self_update busca el "target" en el nombre y no encuentra el .exe
            .identifier(ASSET_NAME)
            .current_version(CURRENT_VERSION)
            .show_download_progress(false)
            .show_output(false)
            .no_confirm(true)
            .build()
            .and_then(|b| b.update());

        match res {
            Ok(st) => set(UpdateStatus::Installed {
                version: normalize_version(st.version()),
            }),
            Err(e) => set(UpdateStatus::Error(format!("Error al instalar: {}", e))),
        }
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

/// Cierra la app y la vuelve a abrir con el ejecutable ya actualizado.
pub fn restart_now() -> ! {
    if let Ok(exe) = std::env::current_exe() {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            // raw_arg: cmd no entiende las comillas escapadas que añade `args`
            let cmd = format!(
                "/C ping -n 2 127.0.0.1 >nul & start \"\" \"{}\"",
                exe.display()
            );
            let _ = std::process::Command::new("cmd")
                .raw_arg(cmd)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }

        #[cfg(not(windows))]
        {
            let exe_s = exe.to_string_lossy().replace('"', "\\\"");
            let cmd = format!("sleep 1; exec \"{}\"", exe_s);
            let _ = std::process::Command::new("sh").args(["-c", &cmd]).spawn();
        }
    }
    std::process::exit(0);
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
