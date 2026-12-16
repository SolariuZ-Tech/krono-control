//! Integración con el sistema: instancia única, bandeja, notificaciones y autoarranque.

use crate::i18n;
use crate::model::*;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

static CTX: OnceLock<egui::Context> = OnceLock::new();
static SHOW: AtomicBool = AtomicBool::new(false);

const PORT: u16 = 47653;

pub fn register_ctx(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

/// Pide mostrar la ventana (se atiende en `App::logic`).
pub fn request_show() {
    SHOW.store(true, Ordering::SeqCst);
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

pub fn take_show_request() -> bool {
    SHOW.swap(false, Ordering::SeqCst)
}

// ---------------------------------------------------------------------------
// Instancia única (socket local con saludo)
// ---------------------------------------------------------------------------

/// `true` si esta es la instancia principal; `false` si ya había otra (a la que se avisa).
pub fn ensure_single_instance() -> bool {
    match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(l) => {
            std::thread::spawn(move || {
                for conn in l.incoming().flatten() {
                    let mut conn = conn;
                    let _ = conn.set_read_timeout(Some(Duration::from_millis(800)));
                    let mut line = String::new();
                    if BufReader::new(&conn).read_line(&mut line).is_ok()
                        && line.trim() == "krono-show"
                    {
                        let _ = conn.write_all(b"krono-ok\n");
                        request_show();
                    }
                }
            });
            true
        }
        Err(_) => {
            if let Ok(mut c) = TcpStream::connect_timeout(
                &([127, 0, 0, 1], PORT).into(),
                Duration::from_millis(500),
            ) {
                let _ = c.set_read_timeout(Some(Duration::from_millis(800)));
                if c.write_all(b"krono-show\n").is_ok() {
                    let mut line = String::new();
                    if BufReader::new(&c).read_line(&mut line).is_ok() && line.trim() == "krono-ok"
                    {
                        return false;
                    }
                }
            }
            true
        }
    }
}

// ---------------------------------------------------------------------------
// Notificaciones (hilo en segundo plano: funciona con la ventana oculta)
// ---------------------------------------------------------------------------

fn notify(title: &str, body: &str) {
    #[cfg(windows)]
    {
        let _ = notify_rust::Notification::new()
            .summary(title)
            .body(body)
            .appname("Krono Control")
            .show();
    }
    #[cfg(not(windows))]
    {
        let _ = (title, body);
    }
}

fn check(data: &Arc<Mutex<State>>) {
    let mut s = data.lock().unwrap();
    let lang = s.lang();
    let now = now_ms();
    let mut changed = false;
    let mut out: Vec<(String, String)> = vec![];
    for tk in s.tasks.iter_mut() {
        if tk.done {
            continue;
        }
        let l = match due_ms(&tk.due) {
            Some(d) => d - now,
            None => continue,
        };
        let nom = format!(
            "{}: {}",
            if tk.is_exam() {
                i18n::t(lang, "exam")
            } else {
                i18n::t(lang, "task")
            },
            tk.title
        );
        if l > 0 && l <= 86_400_000 && !tk.d1 {
            tk.d1 = true;
            changed = true;
            out.push((i18n::t(lang, "notif_1d").to_string(), nom.clone()));
        }
        if l > 0 && l <= 3_600_000 && !tk.h1 {
            tk.h1 = true;
            changed = true;
            out.push((i18n::t(lang, "notif_1h").to_string(), nom.clone()));
        }
        if l <= 0 && !tk.over {
            tk.over = true;
            changed = true;
            out.push((i18n::t(lang, "notif_over").to_string(), nom));
        }
    }
    if changed {
        let _ = save_state(&s);
    }
    drop(s);
    for (t, b) in out {
        notify(&t, &b);
    }
}

pub fn spawn_notifier(data: Arc<Mutex<State>>) {
    std::thread::spawn(move || loop {
        check(&data);
        std::thread::sleep(Duration::from_secs(60));
    });
}

// ---------------------------------------------------------------------------
// Autoarranque (--hidden) y bandeja: sólo Windows
// ---------------------------------------------------------------------------

pub fn setup_autostart() {
    #[cfg(all(windows, not(debug_assertions)))]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(p) = exe.to_str() {
                if let Ok(al) = auto_launch::AutoLaunchBuilder::new()
                    .set_app_name("Krono Control")
                    .set_app_path(p)
                    .set_args(&["--hidden"])
                    .build()
                {
                    let _ = al.enable();
                }
            }
        }
    }
}

pub fn app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(include_bytes!("../icons/128x128.png"))
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

#[cfg(windows)]
pub fn create_tray() -> Option<tray_icon::TrayIcon> {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let menu = Menu::new();
    let open = MenuItem::new("Abrir Krono Control", true, None);
    let quit = MenuItem::new("Salir", true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&quit);
    let open_id = open.id().clone();
    let quit_id = quit.id().clone();

    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id == open_id {
            request_show();
        } else if e.id == quit_id {
            std::process::exit(0);
        }
    }));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            request_show();
        }
    }));

    let (rgba, w, h) = app_icon_rgba()?;
    let icon = Icon::from_rgba(rgba, w, h).ok()?;
    TrayIconBuilder::new()
        .with_tooltip("Krono Control")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()
}
