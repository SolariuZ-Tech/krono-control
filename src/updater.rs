//! Actualización automática desde GitHub Releases.

use std::sync::{Mutex, OnceLock};

const REPO_OWNER: &str = "SolariuZ-Tech";
const REPO_NAME: &str = "krono-control";
const BIN_NAME: &str = "krono-control"; // sin .exe: self_update añade EXE_SUFFIX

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
    rel.assets.iter().any(|a| {
        let n = a.name.to_lowercase();
        n == "krono-control.exe" || n.contains("krono-control")
    })
}

fn check_latest() -> UpdateStatus {
    let list = self_update::backends::github::ReleaseList::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .build()
        .and_then(|b| b.fetch());

    let releases = match list {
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
        if matches!(*st, UpdateStatus::Checking | UpdateStatus::Downloading { .. }) {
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

/// Cierra la app y la vuelve a abrir con el ejecutable ya actualizado.
pub fn restart_now() -> ! {
    if let Ok(exe) = std::env::current_exe() {
        let exe_s = exe.to_string_lossy().replace('"', "\\\"");

        #[cfg(windows)]
        {
            let cmd = format!(
                "timeout /t 1 /nobreak >nul & start \"\" \"{}\"",
                exe_s
            );
            let _ = std::process::Command::new("cmd")
                .args(["/C", &cmd])
                .spawn();
        }

        #[cfg(not(windows))]
        {
            let cmd = format!("sleep 1; exec \"{}\"", exe_s);
            let _ = std::process::Command::new("sh")
                .args(["-c", &cmd])
                .spawn();
        }
    }
    std::process::exit(0);
}