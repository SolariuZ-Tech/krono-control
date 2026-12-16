//! Aplicación principal: estado de la vista, navegación, diálogos y acciones.
//! (equivale a index.html + app.js + ui-modal.js + ui-forms.js)

use crate::i18n::{self, Lang};
use crate::model::{self, *};
use crate::notes;
use crate::pages;
use crate::sys;
use crate::theme::*;
use crate::widgets::*;
use egui::{pos2, vec2, Align, Align2, Area, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Order, Rect, Sense, Shadow, Stroke, Ui, UiBuilder};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Abs,
    Sched,
    Tasks,
    Notes,
    Cfg,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbsMode {
    All,
    Unjust,
    Just,
}

// ---------------------------------------------------------------------------
// Acciones diferidas (las páginas sólo leen el estado y piden cambios)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum CfgField {
    Entity,
    Center,
    Course,
    Student,
    Weeks,
    Limit,
    SlotDur,
}

#[derive(Clone, Debug)]
pub enum Act {
    SetAbsMode(AbsMode),
    AddAbs,
    Quick { m: String, just: bool, slot: i32 },
    DelAbs(String),
    EditAbs(String),
    AddTask,
    ToggleTask(String),
    DelTask(String),
    EditTask(String),
    NoteForTask(String),
    GoNote(String),
    GoTask(String),
    NewNote,
    EditNote(String),
    DelNote(String),
    TogglePin(String),
    OpenPreview(String),
    ChangeLang(String),
    Cfg(CfgField, String),
    AddMod,
    EditMod { idx: usize, field: ModField, val: String },
    DelMod(String),
    AddSlot,
    EditSlot { idx: usize, end: bool, val: String },
    DelSlot(usize),
    ClearSched,
    SetCell { day: u32, idx: usize, code: String },
    ExportPreset,
    ImportPreset,
    CheckUpdates,
    InstallUpdate(String),
    RestartApp,
}

#[derive(Clone, Copy, Debug)]
pub enum ModField {
    Color,
    Name,
    CWk,
    Total,
}

// ---------------------------------------------------------------------------
// Diálogos
// ---------------------------------------------------------------------------

pub struct AlertD {
    pub title: String,
    pub msg: String,
    pub icon: Icon,
    pub ok: String,
}

#[derive(Clone)]
pub enum ConfirmAct {
    DelNote(String),
    DelMod(String),
    ClearSched,
}

pub struct ConfirmD {
    pub title: String,
    pub msg: String,
    pub icon: Icon,
    pub ok_text: String,
    pub action: ConfirmAct,
}

pub struct AbsDraft {
    pub id: String,
    pub m: String,
    pub date: String,
    pub h: String,
    pub just: bool,
    pub note: String,
}

pub struct TaskDraft {
    pub id: String,
    pub title: String,
    pub m: String,
    pub kind: String,
    pub note_id: String,
    pub due: String,
    pub done: bool,
    pub is_exam: bool,
}

pub struct NoteDraft {
    pub id: Option<String>,
    pub for_task: Option<String>,
    pub m: String,
    pub task_id: String,
    pub title: String,
    pub text: String,
    pub color: String,
    pub pin: bool,
}

pub enum FormD {
    Abs(AbsDraft),
    Task(TaskDraft),
    Note(NoteDraft),
}

// ---------------------------------------------------------------------------
// Estado de la vista
// ---------------------------------------------------------------------------

pub struct View {
    pub tab: Tab,
    pub abs_mode: AbsMode,
    pub fm: String,
    pub fd: String,
    pub fh: String,
    pub fu: String,
    pub fj: bool,
    pub fnote: String,
    pub hist_filter: String,
    pub kt: String,
    pub km: String,
    pub kk: String,
    pub kn: String,
    pub kd: String,
    pub nf: String,
    pub nm_color: String,
    pub nm_code: String,
    pub nm_name: String,
    pub nm_wk: String,
    pub nm_tot: String,
    pub ns_start: String,
    pub ns_end: String,
    pub acts: Vec<Act>,
    pub alert: Option<AlertD>,
    pub confirm: Option<ConfirmD>,
    pub form: Option<FormD>,
    pub preview: Option<String>,
    pub hl: Option<(String, Instant)>,
    pub scroll_to: Option<String>,
    pub last_day: String,
    pub save_err: bool,
    pub dirty: bool,
    pub update_notified: bool,
    /// el diálogo abierto son las novedades de esta versión
    pub notes_open: bool,
}

impl View {
    pub fn new() -> Self {
        #[cfg(debug_assertions)]
        let tab0 = match std::env::var("KRONO_TAB").as_deref() {
            Ok("1") => Tab::Sched,
            Ok("2") => Tab::Tasks,
            Ok("3") => Tab::Notes,
            Ok("4") => Tab::Cfg,
            _ => Tab::Abs,
        };
        #[cfg(not(debug_assertions))]
        let tab0 = Tab::Abs;
        View {
            tab: tab0,
            abs_mode: AbsMode::All,
            fm: String::new(),
            fd: today(),
            fh: "1".into(),
            fu: "c".into(),
            fj: false,
            fnote: String::new(),
            hist_filter: String::new(),
            kt: String::new(),
            km: String::new(),
            kk: "tarea".into(),
            kn: String::new(),
            kd: String::new(),
            nf: String::new(),
            nm_color: DEFAULT_COLOR.into(),
            nm_code: String::new(),
            nm_name: String::new(),
            nm_wk: String::new(),
            nm_tot: String::new(),
            ns_start: "14:00".into(),
            ns_end: "15:00".into(),
            acts: vec![],
            alert: None,
            confirm: None,
            form: None,
            preview: None,
            hl: None,
            scroll_to: None,
            last_day: today(),
            save_err: false,
            dirty: false,
            update_notified: false,
            notes_open: false,
        }
    }

    /// ¿Está resaltado este elemento? (2,4 s)
    pub fn highlighted(&self, id: &str) -> bool {
        matches!(&self.hl, Some((i, t)) if i == id && t.elapsed() < Duration::from_millis(2400))
    }
}

pub struct App {
    pub data: Arc<Mutex<State>>,
    pub v: View,
    #[cfg(windows)]
    pub _tray: Option<tray_icon::TrayIcon>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, data: Arc<Mutex<State>>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);
        sys::register_ctx(&cc.egui_ctx);
        let mut app = App {
            data,
            v: View::new(),
            #[cfg(windows)]
            _tray: sys::create_tray(),
        };
        #[cfg(debug_assertions)]
        {
            let s = app.data.lock().unwrap();
            match std::env::var("KRONO_MODAL").as_deref() {
                Ok("note") => app.v.acts.push(Act::EditNote("n1".into())),
                Ok("preview") => app.v.preview = Some("n2".into()),
                Ok("task") => app.v.acts.push(Act::EditTask("t2".into())),
                Ok("alert") => show_alert(&mut app.v, &s, "Mensaje de prueba".into(), None, Icon::Warn),
                Ok("confirm") => app.v.acts.push(Act::DelNote("n1".into())),
                _ => {}
            }
        }
        // Igual que load(): se guarda al arrancar (normaliza el archivo)
        {
            let s = app.data.lock().unwrap();
            app.v.save_err = save_state(&s).is_err();
        }
        app
    }
}

fn sync_view(s: &State, v: &mut View) {
    if !s.mods.iter().any(|m| m.code == v.fm) {
        v.fm = s.mods.first().map(|m| m.code.clone()).unwrap_or_default();
    }
    if !v.hist_filter.is_empty() && !s.mods.iter().any(|m| m.code == v.hist_filter) {
        v.hist_filter.clear();
    }
    if !v.km.is_empty() && !s.mods.iter().any(|m| m.code == v.km) {
        v.km.clear();
    }
    if !v.nf.is_empty() && v.nf != "__general" && !s.mods.iter().any(|m| m.code == v.nf) {
        v.nf.clear();
    }
    if !v.kn.is_empty() && !s.notes.iter().any(|n| n.id == v.kn) {
        v.kn.clear();
    }
    // cambio de día: la fecha del formulario sigue a "hoy"
    let td = today();
    if td != v.last_day {
        if v.fd == v.last_day {
            v.fd = td.clone();
        }
        v.last_day = td;
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if sys::take_show_request() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Cerrar = ocultar en la bandeja
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let data = self.data.clone();
        let mut guard = data.lock().unwrap();
        let s: &mut State = &mut guard;
        sync_view(s, &mut self.v);

        // Novedades de la versión: una sola vez, se marcan como vistas al cerrarlas
        if self.v.alert.is_none() {
            if self.v.notes_open {
                self.v.notes_open = false;
                crate::updater::mark_notes_seen();
            } else if let Some(notes) = crate::updater::take_release_notes() {
                let title = format!("{} v{}", s.t("whats_new"), VERSION);
                show_alert(&mut self.v, s, notes, Some(&title), Icon::Ok);
                self.v.notes_open = true;
            }
        }

        // Aviso automático si hay una actualización disponible
        if !self.v.update_notified && self.v.alert.is_none() {
            if let crate::updater::UpdateStatus::Available { version } = crate::updater::status() {
                self.v.update_notified = true;
                let msg = format!("{} v{}", s.t("update_available"), version);
                let title = s.t("update_title").to_string();
                show_alert(&mut self.v, s, msg, Some(&title), Icon::Ok);
            }
        }

        // ---- fondo
        let full = ui.max_rect();
        ui.painter().rect_filled(full, CornerRadius::ZERO, BG);

        // ---- navegación + contenido (ventana estrecha: barra sólo con iconos)
        let compact = full.width() < 950.0;
        let nav_w = if compact { 64.0 } else { 200.0 };
        let nav_rect = Rect::from_min_size(full.min, vec2(nav_w, full.height()));
        let main_rect = Rect::from_min_max(pos2(full.left() + nav_w, full.top()), full.max);
        {
            let mut nav = ui.new_child(UiBuilder::new().max_rect(nav_rect).layout(Layout::top_down(Align::Min)));
            draw_nav(&mut nav, s, &mut self.v, compact);
        }
        {
            let mut main = ui.new_child(UiBuilder::new().max_rect(main_rect).layout(Layout::top_down(Align::Min)));
            let tab = self.v.tab;
            egui::ScrollArea::vertical()
                .id_salt(("main-scroll", tab as u8))
                .auto_shrink([false, false])
                .show(&mut main, |ui| {
                    let r = ui.available_rect_before_wrap();
                    let w = r.width().min(1060.0);
                    let pad = if r.width() < 900.0 { 22.0 } else { 40.0 };
                    let inner_w = (w - 2.0 * pad).max(300.0);
                    let x0 = r.left() + (r.width() - w) / 2.0 + pad;
                    let top = r.top() + 32.0;
                    let mut page = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(pos2(x0, top), vec2(inner_w, 100000.0)))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    match tab {
                        Tab::Abs => pages::abs_page(&mut page, s, &mut self.v),
                        Tab::Sched => pages::sched_page(&mut page, s, &mut self.v),
                        Tab::Tasks => pages::tasks_page(&mut page, s, &mut self.v),
                        Tab::Notes => notes::notes_page(&mut page, s, &mut self.v),
                        Tab::Cfg => pages::settings_page(&mut page, s, &mut self.v),
                    }
                    let used = page.min_rect();
                    ui.allocate_rect(Rect::from_min_max(r.min, pos2(r.right(), used.bottom() + 56.0)), Sense::hover());
                });
        }

        // ---- modales
        if self.v.preview.is_some() {
            notes::preview_modal(&ctx, s, &mut self.v);
        }
        if self.v.form.is_some() {
            form_modal(&ctx, s, &mut self.v);
        }
        dialogs(&ctx, s, &mut self.v);

        // ---- acciones diferidas
        let acts = std::mem::take(&mut self.v.acts);
        for a in acts {
            apply(a, s, &mut self.v, &ctx);
        }
        if self.v.dirty {
            self.v.dirty = false;
            self.v.save_err = save_state(s).is_err();
        }

        // ---- reloj en vivo, resaltados y actualizaciones en curso
        let animating = matches!(&self.v.hl, Some((_, t)) if t.elapsed() < Duration::from_millis(2500));
        let updater_busy = matches!(
            crate::updater::status(),
            crate::updater::UpdateStatus::Checking
                | crate::updater::UpdateStatus::Downloading { .. }
        );
        if animating || updater_busy {
            ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            self.v.hl = None;
            ctx.request_repaint_after(Duration::from_millis(1000));
        }
    }
}

// ---------------------------------------------------------------------------
// Barra lateral
// ---------------------------------------------------------------------------

fn draw_nav(ui: &mut Ui, s: &State, v: &mut View, compact: bool) {
    let lang = s.lang();
    let top = ui.max_rect().top() + 24.0;
    let x = ui.max_rect().left() + 12.0;
    let w = if compact { 40.0 } else { 176.0 };

    // marca
    let by = top + 2.0;
    let dot_x = if compact { x + w / 2.0 } else { x + 12.0 + 4.5 };
    paint_brand_dot(ui, pos2(dot_x, by + 11.0), 4.5);
    if !compact {
    ui.painter().text(pos2(x + 12.0 + 18.0, by + 11.0), Align2::LEFT_CENTER, "Krono Control", egui::FontId::new(15.0, bold_family()), TX);
    ui.painter().text(pos2(x + w - 12.0, by + 12.0), Align2::RIGHT_CENTER, format!("v{}", VERSION), egui::FontId::new(10.0, egui::FontFamily::Proportional), alpha(MU, 0.8));
    }

    let items: [(Tab, Icon, &str); 5] = [
        (Tab::Abs, Icon::NavAbs, "nav_abs"),
        (Tab::Sched, Icon::Clock, "nav_sched"),
        (Tab::Tasks, Icon::NavTasks, "nav_tasks"),
        (Tab::Notes, Icon::NavNotes, "nav_notes"),
        (Tab::Cfg, Icon::NavSettings, "nav_settings"),
    ];
    let mut y = top + 2.0 + 22.0 + 26.0;
    for (i, (tab, icon, key)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, y), vec2(w, 40.0));
        let resp = ui.interact(r, Id::unique(("nav", i)), Sense::click());
        let on = v.tab == *tab;
        if on || resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(10), fill());
        }
        let col = if on || resp.hovered() { TX } else { MU };
        paint_icon(ui, *icon, Rect::from_center_size(pos2(if compact { r.center().x } else { r.left() + 12.0 + 8.5 }, r.center().y), vec2(17.0, 17.0)), 17.0, if on { BLUE_FOCUS } else { alpha(col, 0.85) });
        if !compact {
            ui.painter().text(pos2(r.left() + 12.0 + 17.0 + 10.0, r.center().y), Align2::LEFT_CENTER, i18n::t(lang, key), egui::FontId::new(14.0, egui::FontFamily::Proportional), col);
        } else if resp.hovered() {
            show_tip(ui.ctx(), i18n::t(lang, key), TX);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            v.tab = *tab;
        }
        y += 42.0;
    }

    // estado de guardado (abajo)
    let bottom = ui.max_rect().bottom() - 24.0;
    let dot = if v.save_err { WA } else { OK };
    let txt_s = if v.save_err { s.t("disk_err") } else { s.t("saved_disk") };
    ui.painter().circle_filled(pos2(dot_x, bottom - 14.0), 3.0, dot);
    if !compact {
    ui.painter().text(pos2(x + 12.0 + 6.0 + 6.0, bottom - 14.0), Align2::LEFT_CENTER, txt_s, egui::FontId::new(11.0, egui::FontFamily::Proportional), MU);
    }
}

// ---------------------------------------------------------------------------
// Modales genéricos
// ---------------------------------------------------------------------------

pub fn backdrop(ctx: &egui::Context, id: &str, order: Order, a: u8) -> bool {
    let screen = ctx.content_rect();
    let mut clicked = false;
    Area::new(Id::unique(id)).order(order).fixed_pos(screen.min).show(ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
        ui.painter().rect_filled(r, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(5, 5, 8, a));
        clicked = resp.clicked();
    });
    clicked
}

pub fn card_area(ctx: &egui::Context, id: &str, order: Order, width: f32, pad: i8, radius: u8, fill_c: Color32, content: impl FnOnce(&mut Ui)) -> Rect {
    let r = Area::new(Id::unique(id)).order(order).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
        Frame::new()
            .fill(fill_c)
            .corner_radius(radius)
            .stroke(Stroke::new(1.0, white(13)))
            .shadow(Shadow { offset: [0, 30], blur: 80, spread: 0, color: Color32::from_black_alpha(150) })
            .inner_margin(Margin::same(pad))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                content(ui);
            });
    });
    r.response.rect
}

pub fn show_alert(v: &mut View, s: &State, msg: String, title: Option<&str>, icon: Icon) {
    v.alert = Some(AlertD {
        title: title.map(|t| t.to_string()).unwrap_or_else(|| s.t("notice").to_string()),
        msg,
        icon,
        ok: s.t("understood").to_string(),
    });
}

fn icon_colors(icon: Icon) -> (Color32, Color32) {
    match icon {
        Icon::Warn => (alpha(WA, 0.15), WA),
        Icon::Danger => (alpha(BA, 0.15), BA),
        Icon::Ok => (alpha(OK, 0.15), OK),
        _ => (Color32::from_rgba_unmultiplied(59, 130, 246, 38), Color32::from_rgb(0x3b, 0x82, 0xf6)),
    }
}

/// Alert y Confirm (sustituyen a alert()/confirm())
fn dialogs(ctx: &egui::Context, s: &mut State, v: &mut View) {
    let lang = s.lang();
    let has_alert = v.alert.is_some();
    let has_confirm = v.confirm.is_some() && !has_alert;
    if !has_alert && !has_confirm {
        return;
    }
    let (title, msg, icon, ok_text, show_cancel) = if let Some(a) = &v.alert {
        (a.title.clone(), a.msg.clone(), a.icon, a.ok.clone(), false)
    } else {
        let c = v.confirm.as_ref().unwrap();
        (c.title.clone(), c.msg.clone(), c.icon, c.ok_text.clone(), true)
    };
    let bd = backdrop(ctx, "dlg-backdrop", Order::Tooltip, 178);
    let mut ok = false;
    let mut cancel = false;
    card_area(ctx, "dlg-card", Order::Debug, 366.0, 26, 18, CARD, |ui| {
        let (circle, col) = icon_colors(icon);
        let (r, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 21.0, circle);
        paint_icon(ui, icon, r, 20.0, col);
        ui.add_space(6.0);
        label(ui, btxt(&title, 17.0, TX));
        // con scroll: las novedades de una release pueden ser largas
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            ui.add(egui::Label::new(txt(&msg, 13.5, MU)).wrap().selectable(false));
        });
        ui.add_space(12.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let danger = icon == Icon::Danger;
            if button_c(ui, None, &ok_text, if danger { BKind::Danger } else { BKind::Primary }, None, Some(88.0)).clicked() {
                ok = true;
            }
            if show_cancel && button_c(ui, None, s.t("cancel"), BKind::Normal, None, Some(88.0)).clicked() {
                cancel = true;
            }
        });
    });
    let (esc, enter) = ctx.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Escape), i.consume_key(Modifiers::NONE, Key::Enter)));
    if esc || bd {
        cancel = true;
    }
    if enter {
        ok = true;
    }
    let _ = lang;
    if has_alert {
        if ok || cancel {
            v.alert = None;
        }
    } else if ok {
        let c = v.confirm.take().unwrap();
        match c.action {
            ConfirmAct::DelNote(id) => {
                for tk in s.tasks.iter_mut() {
                    if tk.note_id == id {
                        tk.note_id.clear();
                    }
                }
                s.notes.retain(|n| n.id != id);
                v.dirty = true;
            }
            ConfirmAct::DelMod(code) => {
                s.mods.retain(|m| m.code != code);
                for n in s.notes.iter_mut() {
                    if n.m == code {
                        n.m.clear();
                    }
                }
                for d in 1..=5u32 {
                    if let Some(row) = s.sched.get_mut(&d) {
                        for c in row.iter_mut() {
                            if *c == code {
                                c.clear();
                            }
                        }
                    }
                }
                v.dirty = true;
            }
            ConfirmAct::ClearSched => {
                let n = s.slots.len();
                for d in 1..=5u32 {
                    s.sched.insert(d, vec![String::new(); n]);
                }
                v.dirty = true;
            }
        }
    } else if cancel {
        v.confirm = None;
    }
}

fn ask_confirm(v: &mut View, title: String, msg: String, icon: Icon, ok_text: String, action: ConfirmAct) {
    v.confirm = Some(ConfirmD { title, msg, icon, ok_text, action });
}

// ---------------------------------------------------------------------------
// Formulario genérico (crear / editar)
// ---------------------------------------------------------------------------

fn field(ui: &mut Ui, label_s: &str, add: impl FnOnce(&mut Ui)) {
    ui.add(egui::Label::new(txt(label_s, 12.0, MU)).selectable(false));
    ui.add_space(-4.0);
    add(ui);
    ui.add_space(4.0);
}

pub fn mod_opts(s: &State, general: bool) -> Vec<DdOpt> {
    let mut v = vec![];
    if general {
        v.push(DdOpt::new("", s.t("general")));
    }
    for m in &s.mods {
        v.push(DdOpt::with_dot(m.code.clone(), format!("{} · {}", m.code, m.name), hex_to_color(&m.color)));
    }
    v
}

pub fn note_options(s: &State) -> Vec<DdOpt> {
    let mut v = vec![DdOpt::new("", "Sin nota vinculada")];
    for n in &s.notes {
        let base = if !n.title.is_empty() {
            &n.title
        } else if !n.text.is_empty() {
            &n.text
        } else {
            "Nota sin título"
        };
        let mut label: String = base.chars().take(24).collect();
        if base.chars().count() > 24 {
            label.push('…');
        }
        v.push(DdOpt::new(
            n.id.clone(),
            if n.m.is_empty() { label } else { format!("[{}] {}", n.m, label) },
        ));
    }
    v
}

fn task_options_for_notes(s: &State) -> Vec<DdOpt> {
    let mut v = vec![DdOpt::new("", "Ninguna tarea vinculada")];
    for tk in &s.tasks {
        let mut base: String = tk.title.chars().take(24).collect();
        if tk.title.chars().count() > 24 {
            base.push('…');
        }
        v.push(DdOpt::new(
            tk.id.clone(),
            format!(
                "{}{}",
                if tk.m.is_empty() { String::new() } else { format!("[{}] ", tk.m) },
                base
            ),
        ));
    }
    v
}

fn form_modal(ctx: &egui::Context, s: &mut State, v: &mut View) {
    let lang = s.lang();
    let blocked = v.alert.is_some() || v.confirm.is_some();
    let popup_open = popup_owner(ctx).is_some();
    let bd = backdrop(ctx, "form-backdrop", Order::Middle, 178);

    let title = match v.form.as_ref().unwrap() {
        FormD::Abs(_) => s.t("edit_abs").to_string(),
        FormD::Task(d) => if d.is_exam { s.t("edit_exam") } else { s.t("edit_task") }.to_string(),
        FormD::Note(d) => if d.id.is_some() { s.t("edit_note") } else { s.t("new_note") }.to_string(),
    };
    let mut save = false;
    let mut cancel = false;
    let ent = s.entity_singular();
    let mod_o = mod_opts(s, false);
    let mod_og = mod_opts(s, true);
    let note_o = note_options(s);
    let task_o = task_options_for_notes(s);
    let color_o: Vec<DdOpt> = NOTE_COLORS
        .iter()
        .map(|c| DdOpt::with_dot(c.0, i18n::color_name(lang, c.0), Color32::from_rgb(c.1[0], c.1[1], c.1[2])))
        .collect();
    let kind_o = vec![DdOpt::new("tarea", s.t("task")), DdOpt::new("examen", s.t("exam"))];
    let ta_id = Id::unique("form-textarea");
    let ta_focused = ctx.memory(|m| m.has_focus(ta_id));

    let form = v.form.as_mut().unwrap();
    card_area(ctx, "form-card", Order::Foreground, 428.0, 26, 18, CARD, |ui| {
        label(ui, btxt(&title, 17.0, TX));
        ui.add_space(6.0);
        let w = ui.available_width();
        egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.58).auto_shrink([true, true]).show(ui, |ui| {
            ui.set_width(w - 8.0);
            let fw = w - 8.0;
            ui.spacing_mut().item_spacing = vec2(8.0, 12.0);
            match form {
                FormD::Abs(d) => {
                    field(ui, &ent, |ui| {
                        dropdown(ui, "f-m", &mut d.m, &mod_o, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, s.t("date"), |ui| {
                        picker(ui, "f-date", &mut d.date, PickKind::Date, lang, PickStyle { width: Some(fw), cell: false });
                    });
                    field(ui, s.t("hours"), |ui| {
                        number_box(ui, Id::unique("f-h"), &mut d.h, NumOpts { min: 0.05, max: 50.0, step: 0.05, width: fw, compact: false, hint: "" });
                    });
                    checkbox_labeled(ui, &mut d.just, s.t("justified"), TX);
                    field(ui, s.t("note"), |ui| {
                        text_input(ui, &mut d.note, "", fw);
                    });
                }
                FormD::Task(d) => {
                    field(ui, s.t("title"), |ui| {
                        text_input(ui, &mut d.title, "", fw);
                    });
                    field(ui, &ent, |ui| {
                        dropdown(ui, "f-m", &mut d.m, &mod_og, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, s.t("kind"), |ui| {
                        dropdown(ui, "f-k", &mut d.kind, &kind_o, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, "Nota vinculada", |ui| {
                        dropdown(ui, "f-n", &mut d.note_id, &note_o, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, s.t("due_date"), |ui| {
                        picker(ui, "f-due", &mut d.due, PickKind::DateTime, lang, PickStyle { width: Some(fw), cell: false });
                    });
                    checkbox_labeled(ui, &mut d.done, s.t("completed"), TX);
                }
                FormD::Note(d) => {
                    field(ui, &ent, |ui| {
                        dropdown(ui, "f-m", &mut d.m, &mod_og, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, "Tarea vinculada", |ui| {
                        dropdown(ui, "f-t", &mut d.task_id, &task_o, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    field(ui, s.t("title_opt"), |ui| {
                        text_input(ui, &mut d.title, s.t("title_ex"), fw);
                    });
                    field(ui, &format!("{} (**negrita**, *cursiva*, __subrayado__, ==resaltado==, Tab + - / 1.)", s.t("note")), |ui| {
                        let r = ui.add(
                            egui::TextEdit::multiline(&mut d.text)
                                .id(ta_id)
                                .hint_text(txt(s.t("note_ph"), 14.0, PLACEHOLDER))
                                .desired_rows(6)
                                .desired_width(fw)
                                .margin(Margin::symmetric(9, 8))
                                .lock_focus(true)
                                .text_color(TX),
                        );
                        let _ = r;
                    });
                    field(ui, s.t("color"), |ui| {
                        dropdown(ui, "f-c", &mut d.color, &color_o, DdStyle { width: Some(fw), ..Default::default() });
                    });
                    checkbox_labeled(ui, &mut d.pin, s.t("pin_top"), TX);
                }
            }
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button_c(ui, None, s.t("save"), BKind::Primary, None, Some(88.0)).clicked() {
                save = true;
            }
            if button_c(ui, None, s.t("cancel"), BKind::Normal, None, Some(88.0)).clicked() {
                cancel = true;
            }
        });
    });

    if !blocked && !popup_open {
        let (esc, enter) = ctx.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Escape), if !ta_focused { i.consume_key(Modifiers::NONE, Key::Enter) } else { false }));
        if esc {
            cancel = true;
        }
        if enter {
            save = true;
        }
        if bd {
            cancel = true;
        }
    }

    if cancel && !save {
        v.form = None;
        return;
    }
    if save {
        submit_form(s, v);
    }
}

fn submit_form(s: &mut State, v: &mut View) {
    let form = v.form.take().unwrap();
    match form {
        FormD::Abs(d) => {
            if let Some(x) = s.abs.iter_mut().find(|a| a.id == d.id) {
                x.m = d.m;
                if !d.date.is_empty() {
                    x.date = d.date;
                }
                let hv: f64 = d.h.trim().replace(',', ".").parse().unwrap_or(0.0);
                x.h = round2(if hv == 0.0 { 1.0 } else { hv }).max(0.05);
                x.just = d.just;
                x.note = d.note.trim().to_string();
            }
            v.dirty = true;
        }
        FormD::Task(d) => {
            if d.title.trim().is_empty() || d.due.is_empty() {
                let msg = s.t("missing_title_date").to_string();
                let t = s.t("cant_save").to_string();
                v.form = Some(FormD::Task(d)); // se conserva lo escrito
                v.alert = Some(AlertD { title: t, msg, icon: Icon::Warn, ok: s.t("understood").to_string() });
                return;
            }
            let id = d.id.clone();
            for n in s.notes.iter_mut() {
                if n.task_id == id && n.id != d.note_id {
                    n.task_id.clear();
                }
            }
            if !d.note_id.is_empty() {
                if let Some(n) = s.notes.iter_mut().find(|n| n.id == d.note_id) {
                    n.task_id = id.clone();
                }
            }
            if let Some(tk) = s.tasks.iter_mut().find(|t| t.id == id) {
                if tk.due != d.due {
                    tk.d1 = false;
                    tk.h1 = false;
                    tk.over = false;
                }
                tk.title = d.title.trim().to_string();
                tk.m = d.m;
                tk.kind = d.kind;
                tk.note_id = d.note_id;
                tk.due = d.due;
                tk.done = d.done;
            }
            v.dirty = true;
        }
        FormD::Note(d) => {
            if d.title.trim().is_empty() && d.text.trim().is_empty() {
                let msg = s.t("empty_note").to_string();
                let t = s.t("cant_save").to_string();
                v.form = Some(FormD::Note(d));
                v.alert = Some(AlertD { title: t, msg, icon: Icon::Warn, ok: s.t("understood").to_string() });
                return;
            }
            let now = now_iso();
            match d.id.clone() {
                Some(id) => {
                    if let Some(n) = s.notes.iter_mut().find(|n| n.id == id) {
                        n.m = d.m;
                        n.task_id = d.task_id.clone();
                        n.title = d.title.trim().to_string();
                        n.text = d.text.trim().to_string();
                        n.color = d.color;
                        n.pin = d.pin;
                        n.updated = now;
                    }
                    sync_note_task_link(s, &id, &d.task_id);
                }
                None => {
                    let new_id = uid();
                    let task_id = match &d.for_task {
                        Some(t) => if d.task_id.is_empty() { t.clone() } else { d.task_id.clone() },
                        None => d.task_id.clone(),
                    };
                    s.notes.push(Note {
                        id: new_id.clone(),
                        m: d.m,
                        task_id: task_id.clone(),
                        title: d.title.trim().to_string(),
                        text: d.text.trim().to_string(),
                        color: d.color,
                        pin: d.pin,
                        created: now.clone(),
                        updated: now,
                    });
                    if let Some(t) = &d.for_task {
                        if let Some(tk) = s.tasks.iter_mut().find(|x| &x.id == t) {
                            tk.note_id = new_id.clone();
                        }
                    } else {
                        sync_note_task_link(s, &new_id, &task_id);
                    }
                }
            }
            v.dirty = true;
        }
    }
}

fn sync_note_task_link(s: &mut State, note_id: &str, new_task_id: &str) {
    for tk in s.tasks.iter_mut() {
        if tk.note_id == note_id && tk.id != new_task_id {
            tk.note_id.clear();
        }
    }
    if !new_task_id.is_empty() {
        if let Some(t) = s.tasks.iter_mut().find(|t| t.id == new_task_id) {
            t.note_id = note_id.to_string();
        }
    }
}

// ---------------------------------------------------------------------------
// Acciones
// ---------------------------------------------------------------------------

fn go_to(v: &mut View, tab: Tab, id: &str) {
    v.tab = tab;
    v.hl = Some((id.to_string(), Instant::now()));
    v.scroll_to = Some(id.to_string());
}

fn apply(a: Act, s: &mut State, v: &mut View, ctx: &egui::Context) {
    match a {
        Act::CheckUpdates => crate::updater::check_async(),
        Act::InstallUpdate(version) => crate::updater::install_async(version),
        Act::RestartApp => crate::updater::restart_now(),
        Act::SetAbsMode(m) => v.abs_mode = m,
        Act::AddAbs => {
            if s.mods.is_empty() {
                return;
            }
            let raw: f64 = v.fh.trim().replace(',', ".").parse().unwrap_or(0.0);
            let raw = if raw == 0.0 { 1.0 } else { raw }.max(0.05);
            let dur = s.slot_dur_or_60();
            let hours = if v.fu == "c" { round2(raw * dur / 60.0) } else { round2(raw) };
            let auto_note = if v.fu == "c" && dur != 60.0 { format!("{} {}", fmt_num(raw), s.t("classes").to_lowercase()) } else { String::new() };
            let user_note = v.fnote.trim().to_string();
            let note = [user_note, auto_note].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
            s.abs.push(Absence {
                id: uid(),
                m: v.fm.clone(),
                date: if v.fd.is_empty() { today() } else { v.fd.clone() },
                h: hours,
                just: v.fj,
                note,
                slot: None,
            });
            v.fnote.clear();
            v.dirty = true;
        }
        Act::Quick { m, just, slot } => {
            let sl = if slot >= 0 { s.slots.get(slot as usize).cloned() } else { None };
            let minutes = match &sl {
                Some(x) => s.slot_minutes(x),
                None => s.slot_dur_or_60(),
            };
            s.abs.push(Absence {
                id: uid(),
                m,
                date: today(),
                h: round2(minutes / 60.0),
                just,
                note: s.t("sched_note").to_string(),
                slot: sl.map(|x| x.key()),
            });
            v.dirty = true;
        }
        Act::DelAbs(id) => {
            s.abs.retain(|x| x.id != id);
            v.dirty = true;
        }
        Act::EditAbs(id) => {
            if let Some(x) = s.abs.iter().find(|a| a.id == id) {
                v.form = Some(FormD::Abs(AbsDraft { id, m: x.m.clone(), date: x.date.clone(), h: fmt_num(x.h), just: x.just, note: x.note.clone() }));
            }
        }
        Act::AddTask => {
            if v.kt.is_empty() || v.kd.is_empty() {
                show_alert(v, s, s.t("missing_title_date").to_string(), Some(s.t("cant_add")), Icon::Warn);
                return;
            }
            let id = uid();
            let chosen = v.kn.clone();
            s.tasks.push(Task {
                id: id.clone(),
                title: v.kt.clone(),
                m: v.km.clone(),
                kind: v.kk.clone(),
                due: v.kd.clone(),
                done: false,
                note_id: chosen.clone(),
                d1: false,
                h1: false,
                over: false,
            });
            if !chosen.is_empty() {
                if let Some(n) = s.notes.iter_mut().find(|n| n.id == chosen) {
                    n.task_id = id;
                }
            }
            v.kt.clear();
            v.kn.clear();
            v.dirty = true;
        }
        Act::ToggleTask(id) => {
            if let Some(t) = s.tasks.iter_mut().find(|t| t.id == id) {
                t.done = !t.done;
            }
            v.dirty = true;
        }
        Act::DelTask(id) => {
            for n in s.notes.iter_mut() {
                if n.task_id == id {
                    n.task_id.clear();
                }
            }
            s.tasks.retain(|t| t.id != id);
            v.dirty = true;
        }
        Act::EditTask(id) => {
            if let Some(t) = s.tasks.iter().find(|t| t.id == id) {
                v.form = Some(FormD::Task(TaskDraft {
                    id,
                    title: t.title.clone(),
                    m: t.m.clone(),
                    kind: t.kind.clone(),
                    note_id: t.note_id.clone(),
                    due: t.due.clone(),
                    done: t.done,
                    is_exam: t.is_exam(),
                }));
            }
        }
        Act::NoteForTask(id) => {
            if let Some(t) = s.tasks.iter().find(|t| t.id == id) {
                v.form = Some(FormD::Note(NoteDraft {
                    id: None,
                    for_task: Some(id.clone()),
                    m: t.m.clone(),
                    task_id: id,
                    title: t.title.clone(),
                    text: String::new(),
                    color: if t.is_exam() { "rosa".into() } else { "amarillo".into() },
                    pin: false,
                }));
            }
        }
        Act::GoNote(id) => {
            if let Some(n) = s.notes.iter().find(|n| n.id == id) {
                if !v.nf.is_empty() {
                    let ok = if v.nf == "__general" { n.m.is_empty() } else { n.m == v.nf };
                    if !ok {
                        v.nf.clear();
                    }
                }
            }
            go_to(v, Tab::Notes, &id);
        }
        Act::GoTask(id) => go_to(v, Tab::Tasks, &id),
        Act::NewNote => {
            let m = if !v.nf.is_empty() && v.nf != "__general" { v.nf.clone() } else { String::new() };
            v.form = Some(FormD::Note(NoteDraft { id: None, for_task: None, m, task_id: String::new(), title: String::new(), text: String::new(), color: "amarillo".into(), pin: false }));
        }
        Act::EditNote(id) => {
            if let Some(n) = s.notes.iter().find(|n| n.id == id) {
                v.form = Some(FormD::Note(NoteDraft {
                    id: Some(id),
                    for_task: None,
                    m: n.m.clone(),
                    task_id: n.task_id.clone(),
                    title: n.title.clone(),
                    text: n.text.clone(),
                    color: n.color.clone(),
                    pin: n.pin,
                }));
            }
        }
        Act::DelNote(id) => {
            ask_confirm(v, s.t("del_note_t").into(), s.t("del_note_q").into(), Icon::Danger, s.t("delete").into(), ConfirmAct::DelNote(id));
        }
        Act::TogglePin(id) => {
            if let Some(n) = s.notes.iter_mut().find(|n| n.id == id) {
                n.pin = !n.pin;
            }
            v.dirty = true;
        }
        Act::OpenPreview(id) => v.preview = Some(id),
        Act::ChangeLang(code) => {
            if !Lang::is_valid(&code) {
                return;
            }
            popup_set(ctx, None);
            let prev_default = s.t("default_entity").to_string();
            s.lang = code;
            if s.entity_label.is_empty() || s.entity_label == prev_default {
                s.entity_label = s.t("default_entity").to_string();
            }
            v.dirty = true;
        }
        Act::Cfg(f, val) => {
            let num = |x: &str| x.trim().replace(',', ".").parse::<f64>().ok().filter(|n| *n != 0.0);
            match f {
                CfgField::Entity => {
                    let e = val.trim();
                    if !e.is_empty() {
                        s.entity_label = e.to_string();
                    }
                }
                CfgField::Center => s.profile.center = val.trim().to_string(),
                CfgField::Course => s.profile.course = val.trim().to_string(),
                CfgField::Student => s.profile.student = val.trim().to_string(),
                CfgField::Weeks => s.weeks = num(&val).unwrap_or(33.0).max(1.0),
                CfgField::Limit => s.limit = num(&val).unwrap_or(15.0).clamp(1.0, 100.0),
                CfgField::SlotDur => s.slot_dur = num(&val).unwrap_or(60.0).clamp(10.0, 240.0),
            }
            v.dirty = true;
        }
        Act::AddMod => {
            let code = v.nm_code.trim().to_uppercase();
            let name = v.nm_name.trim().to_string();
            let c_wk = v.nm_wk.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0).max(0.0);
            let tot = v.nm_tot.trim();
            let total = if tot.is_empty() { None } else { tot.replace(',', ".").parse::<f64>().ok() };
            if code.is_empty() || name.is_empty() {
                show_alert(v, s, s.t("put_code_name").to_string(), Some(s.t("missing_data")), Icon::Warn);
                return;
            }
            if s.mods.iter().any(|m| m.code == code) {
                show_alert(v, s, i18n::dup_code_msg(s.lang(), &code), Some(s.t("dup_code")), Icon::Warn);
                return;
            }
            let color = if v.nm_color.is_empty() { DEFAULT_COLOR.to_string() } else { v.nm_color.clone() };
            s.mods.push(Module { code, name, c_wk, total, color });
            v.nm_code.clear();
            v.nm_name.clear();
            v.nm_wk.clear();
            v.nm_tot.clear();
            v.nm_color = DEFAULT_COLOR.into();
            v.dirty = true;
        }
        Act::EditMod { idx, field, val } => {
            if let Some(m) = s.mods.get_mut(idx) {
                let num = val.trim().replace(',', ".").parse::<f64>().ok().filter(|n| *n != 0.0);
                match field {
                    ModField::CWk => m.c_wk = num.unwrap_or(0.0).max(0.0),
                    ModField::Total => m.total = if val.trim().is_empty() { None } else { Some(num.unwrap_or(0.0).max(0.5)) },
                    ModField::Name => {
                        if !val.trim().is_empty() {
                            m.name = val.trim().to_string();
                        }
                    }
                    ModField::Color => m.color = if val.is_empty() { DEFAULT_COLOR.into() } else { val },
                }
            }
            v.dirty = true;
        }
        Act::DelMod(code) => {
            ask_confirm(v, s.t("del_mod_t").into(), i18n::del_mod_q(s.lang(), &code), Icon::Danger, s.t("delete").into(), ConfirmAct::DelMod(code));
        }
        Act::AddSlot => {
            let start = v.ns_start.clone();
            if start.is_empty() {
                return;
            }
            let end = if v.ns_end.is_empty() { hhmm(mins(&start) + s.slot_dur_or_60() as i32) } else { v.ns_end.clone() };
            if s.slots.iter().any(|x| x.start == start && x.end == end) {
                return;
            }
            s.slots.push(Slot { start, end });
            // las franjas nuevas se añaden con huecos vacíos en cada día
            for d in 1..=5u32 {
                let row = s.sched.entry(d).or_default();
                while row.len() < s.slots.len() {
                    row.push(String::new());
                }
            }
            s.sort_slots();
            v.dirty = true;
        }
        Act::EditSlot { idx, end, val } => {
            if val.is_empty() || idx >= s.slots.len() {
                return;
            }
            let mut next = s.slots[idx].clone();
            if end {
                next.end = val;
            } else {
                next.start = val;
                if mins(&next.end) <= mins(&next.start) {
                    next.end = hhmm(mins(&next.start) + s.slot_dur_or_60() as i32);
                }
            }
            if s.slots.iter().enumerate().any(|(i, x)| i != idx && x.start == next.start && x.end == next.end) {
                show_alert(v, s, i18n::dup_time_msg(s.lang(), &format!("{}-{}", next.start, next.end)), Some(s.t("dup_time")), Icon::Warn);
                return;
            }
            s.slots[idx] = next;
            s.sort_slots();
            v.dirty = true;
        }
        Act::DelSlot(idx) => {
            if idx < s.slots.len() {
                s.slots.remove(idx);
                for d in 1..=5u32 {
                    if let Some(row) = s.sched.get_mut(&d) {
                        if idx < row.len() {
                            row.remove(idx);
                        }
                    }
                }
                s.recalc_weekly_classes(true);
                v.dirty = true;
            }
        }
        Act::ClearSched => {
            ask_confirm(v, s.t("clear_sched_t").into(), s.t("clear_sched_q").into(), Icon::Danger, s.t("clear_btn").into(), ConfirmAct::ClearSched);
        }
        Act::SetCell { day, idx, code } => {
            let n = s.slots.len();
            let row = s.sched.entry(day).or_insert_with(|| vec![String::new(); n]);
            while row.len() < n {
                row.push(String::new());
            }
            if idx < row.len() {
                row[idx] = code;
            }
            s.recalc_weekly_classes(true);
            v.dirty = true;
        }
        Act::ExportPreset => {
            let mut preset = s.clone();
            preset.profile.student.clear();
            preset.abs.clear();
            preset.tasks.clear();
            preset.notes.clear();
            let base = if !s.profile.course.is_empty() { s.profile.course.clone() } else if !s.profile.center.is_empty() { s.profile.center.clone() } else { "plantilla".into() };
            let slug: String = {
                let mut out = String::new();
                let mut last_us = false;
                for c in base.to_lowercase().chars() {
                    if c.is_ascii_alphanumeric() {
                        out.push(c);
                        last_us = false;
                    } else if !last_us {
                        out.push('_');
                        last_us = true;
                    }
                }
                out
            };
            if let Ok(json) = serde_json::to_string_pretty(&preset) {
                if let Some(path) = rfd::FileDialog::new().set_file_name(format!("krono_plantilla_{}.json", slug)).add_filter("JSON", &["json"]).save_file() {
                    let _ = std::fs::write(path, json);
                }
            }
        }
        Act::ImportPreset => {
            if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                let title = s.t("import_t").to_string();
                match std::fs::read_to_string(&path).ok().and_then(|r| serde_json::from_str::<serde_json::Value>(&r).ok()) {
                    Some(data) => {
                        if data.get("mods").is_none() || data.get("sched").is_none() {
                            show_alert(v, s, s.t("invalid_file").to_string(), Some(&title), Icon::Warn);
                        } else {
                            *s = model::migrate_state(&data);
                            v.dirty = true;
                            show_alert(v, s, s.t("import_ok").to_string(), Some(&title), Icon::Ok);
                        }
                    }
                    None => show_alert(v, s, s.t("json_err").to_string(), Some(&title), Icon::Danger),
                }
            }
        }
    }
}