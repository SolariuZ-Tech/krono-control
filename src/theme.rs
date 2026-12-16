//! Colores, fuentes, estilo global e iconos (mismos valores que style.css).

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const BG: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0e);
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x15, 0x1a);
pub const TX: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf4);
pub const MU: Color32 = Color32::from_rgb(0x84, 0x84, 0x8f);
pub const OK: Color32 = Color32::from_rgb(0x10, 0xb9, 0x81);
pub const WA: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);
pub const WA_U: Color32 = Color32::from_rgb(0xfd, 0xe0, 0x47);
pub const WA_J: Color32 = Color32::from_rgb(0xfb, 0x92, 0x3c);
pub const BA: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);
pub const BA_J: Color32 = Color32::from_rgb(0xb9, 0x1c, 0x1c);
pub const JU: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);
pub const PLACEHOLDER: Color32 = Color32::from_rgb(0x5f, 0x5f, 0x6a);
pub const BLUE_FOCUS: Color32 = Color32::from_rgb(0x93, 0xc5, 0xfd);

/// rgba(255,255,255,a) sobre el fondo
pub fn white(a: u8) -> Color32 {
    Color32::from_white_alpha(a)
}
pub fn fill() -> Color32 {
    white(13) // 0.05
}
pub fn hover() -> Color32 {
    white(15) // 0.06
}
pub fn fill_hover() -> Color32 {
    white(23) // 0.09
}
pub fn border() -> Color32 {
    white(18) // 0.07
}
pub fn focus_ring() -> Stroke {
    Stroke::new(2.0, Color32::from_rgba_unmultiplied(147, 197, 253, 90))
}

pub fn hex_to_color(h: &str) -> Color32 {
    let h = h.trim_start_matches('#');
    if h.len() != 6 {
        return MU;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0x71);
    Color32::from_rgb(p(0), p(2), p(4))
}

pub fn color_to_hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Color con alfa (0..1) para componer sobre cualquier fondo
pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0).round() as u8)
}

/// Color del código del módulo: color-mix(c 55%, #fff)
pub fn badge_color(c: Color32) -> Color32 {
    mix(c, Color32::WHITE, 0.45)
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn txt(s: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(s.into()).size(size).color(color)
}

pub fn btxt(s: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(s.into())
        .font(FontId::new(size, bold_family()))
        .color(color)
}

// ---------------------------------------------------------------------------
// Fuentes: se usan las del sistema (Segoe UI en Windows) con respaldo a las de egui
// ---------------------------------------------------------------------------

fn read_first(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let regular = read_first(&[
        r"C:\Windows\Fonts\segoeui.ttf",
        "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
        "/usr/share/fonts/opentype/inter/Inter-Regular.otf",
        "/System/Library/Fonts/SFNS.ttf",
    ]);
    let bold = read_first(&[
        r"C:\Windows\Fonts\segoeuib.ttf",
        r"C:\Windows\Fonts\seguisb.ttf",
        "/usr/share/fonts/truetype/inter/Inter-Bold.ttf",
        "/usr/share/fonts/opentype/inter/Inter-Bold.otf",
    ]);
    let emoji = read_first(&[r"C:\Windows\Fonts\seguiemj.ttf"]);
    let symbols = read_first(&[r"C:\Windows\Fonts\seguisym.ttf"]);

    let mut prop: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut bold_list: Vec<String> = Vec::new();

    if let Some(d) = regular {
        fonts
            .font_data
            .insert("sys-regular".into(), Arc::new(FontData::from_owned(d)));
        prop.insert(0, "sys-regular".into());
    }
    if let Some(d) = bold {
        fonts
            .font_data
            .insert("sys-bold".into(), Arc::new(FontData::from_owned(d)));
        bold_list.push("sys-bold".into());
    }
    if let Some(d) = symbols {
        fonts
            .font_data
            .insert("sys-symbols".into(), Arc::new(FontData::from_owned(d)));
        prop.push("sys-symbols".into());
    }
    if let Some(d) = emoji {
        fonts
            .font_data
            .insert("sys-emoji".into(), Arc::new(FontData::from_owned(d)));
        prop.push("sys-emoji".into());
    }
    bold_list.extend(prop.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(bold_family(), bold_list);
    ctx.set_fonts(fonts);
}

pub fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.interact_size = Vec2::new(32.0, 36.0);
    style.spacing.window_margin = Margin::same(0);
    style.interaction.selectable_labels = false;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.scroll.floating_allocated_width = 0.0;
    style.spacing.scroll.foreground_color = false;

    use egui::TextStyle::*;
    style
        .text_styles
        .insert(Body, FontId::new(14.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(Button, FontId::new(14.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(Small, FontId::new(12.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(Heading, FontId::new(16.0, bold_family()));
    style
        .text_styles
        .insert(Monospace, FontId::new(13.0, FontFamily::Monospace));

    let v = &mut style.visuals;
    v.dark_mode = true;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = fill();
    v.faint_bg_color = fill();
    v.window_stroke = Stroke::NONE;
    v.override_text_color = None;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(147, 197, 253, 80);
    v.selection.stroke = Stroke::new(2.0, Color32::from_rgba_unmultiplied(147, 197, 253, 90));
    v.text_cursor.stroke = Stroke::new(1.5, TX);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TX);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border());
    v.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    v.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.fg_stroke = Stroke::new(1.0, TX);
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = egui::CornerRadius::same(9);
        w.expansion = 0.0;
    }
    v.widgets.inactive.bg_fill = fill();
    v.widgets.inactive.weak_bg_fill = fill();
    v.widgets.hovered.bg_fill = fill_hover();
    v.widgets.hovered.weak_bg_fill = fill_hover();
    v.widgets.active.bg_fill = fill_hover();
    v.widgets.active.weak_bg_fill = fill_hover();
    v.widgets.open.bg_fill = fill_hover();
    v.widgets.open.weak_bg_fill = fill_hover();
    ctx.set_global_style(style);
}

// ---------------------------------------------------------------------------
// Iconos (mismos trazos SVG que la versión web), renderizados con resvg vía egui_extras
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Trash,
    Check,
    X,
    Clock,
    Warn,
    Danger,
    Ok,
    Edit,
    Pin,
    PinFilled,
    Chev,
    ChevUp,
    Cal,
    Left,
    Right,
    Plus,
    Minus,
    NavAbs,
    NavTasks,
    NavNotes,
    NavSettings,
    Grid,
}

impl Icon {
    fn inner(self) -> &'static str {
        match self {
            Icon::Trash => {
                r#"<polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#
            }
            Icon::Check => r#"<polyline points="20 6 9 17 4 12"/>"#,
            Icon::X => {
                r#"<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>"#
            }
            Icon::Clock => {
                r#"<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>"#
            }
            Icon::Warn => {
                r#"<path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/>"#
            }
            Icon::Danger => {
                r#"<circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/>"#
            }
            Icon::Ok => {
                r#"<path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/>"#
            }
            Icon::Edit => {
                r#"<path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4z"/>"#
            }
            Icon::Pin | Icon::PinFilled => {
                r#"<path d="M12 17v5"/><path d="M9 3h6l-1 7 3 3v2H7v-2l3-3z"/>"#
            }
            Icon::Chev => r#"<polyline points="6 9 12 15 18 9"/>"#,
            Icon::ChevUp => r#"<polyline points="18 15 12 9 6 15"/>"#,
            Icon::Cal => {
                r#"<rect x="3" y="4" width="18" height="18" rx="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>"#
            }
            Icon::Left => r#"<polyline points="15 18 9 12 15 6"/>"#,
            Icon::Right => r#"<polyline points="9 18 15 12 9 6"/>"#,
            Icon::Plus => {
                r#"<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>"#
            }
            Icon::Minus => r#"<line x1="5" y1="12" x2="19" y2="12"/>"#,
            Icon::NavAbs => r#"<path d="M18 20V10M12 20V4M6 20v-6"/>"#,
            Icon::NavTasks => {
                r#"<path d="M9 11l3 3L22 4"/><path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/>"#
            }
            Icon::NavNotes => {
                r#"<path d="M14.5 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8.5z"/><polyline points="14 3 14 9 20 9"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="13" y2="17"/>"#
            }
            Icon::NavSettings => {
                r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#
            }
            Icon::Grid => {
                r#"<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/>"#
            }
        }
    }
}

type IconCache = Mutex<HashMap<(Icon, [u8; 3]), (String, Arc<[u8]>)>>;

fn icon_source(icon: Icon, c: Color32) -> egui::ImageSource<'static> {
    static CACHE: OnceLock<IconCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = cache.lock().unwrap();
    let key = (icon, [c.r(), c.g(), c.b()]);
    let (uri, bytes) = g.entry(key).or_insert_with(|| {
        let hex = color_to_hex(c);
        let fill = if icon == Icon::PinFilled { hex.as_str() } else { "none" };
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"{fill}\" stroke=\"{hex}\" stroke-width=\"2\">{}</svg>",
            icon.inner()
        );
        (format!("bytes://krono-{:?}-{}.svg", icon, hex.trim_start_matches('#')), Arc::from(svg.into_bytes().into_boxed_slice()))
    });
    egui::ImageSource::Bytes {
        uri: uri.clone().into(),
        bytes: egui::load::Bytes::Shared(bytes.clone()),
    }
}

/// Dibuja un icono centrado en `rect` con lado `size`.
pub fn paint_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, size: f32, color: Color32) {
    let r = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    let src = icon_source(icon, color);
    egui::Image::new(src).paint_at(ui, r);
}

/// Icono como widget (reserva espacio).
pub fn icon_widget(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint_icon(ui, icon, rect, size, color);
    resp
}

/// Círculo con degradado 135° (#60a5fa → #a78bfa), logotipo de la barra lateral
pub fn paint_brand_dot(ui: &egui::Ui, center: egui::Pos2, radius: f32) {
    let a = Color32::from_rgb(0x60, 0xa5, 0xfa);
    let b = Color32::from_rgb(0xa7, 0x8b, 0xfa);
    let mut mesh = egui::epaint::Mesh::default();
    let n = 28;
    mesh.colored_vertex(center, mix(a, b, 0.5));
    for i in 0..=n {
        let ang = i as f32 / n as f32 * std::f32::consts::TAU;
        let (s, c) = ang.sin_cos();
        let t = ((c + s) * 0.5 + 1.0) * 0.5; // proyección diagonal 0..1
        mesh.colored_vertex(center + Vec2::new(c, s) * radius, mix(a, b, t));
    }
    for i in 0..n {
        mesh.add_triangle(0, i as u32 + 1, i as u32 + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}
