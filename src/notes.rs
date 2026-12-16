//! Página de Notas: post-its, marcado propio y vista previa cuadrada
//! (equivale a js/pages/notes.js)

use crate::app::*;
use crate::i18n;
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use egui::{
    pos2, vec2, Align, Align2, Area, Color32, CornerRadius, FontId, Frame, Id, Key, Layout, Margin,
    Modifiers, Order, Rect, RichText, Sense, Shadow, Shape, Stroke, StrokeKind, Ui, UiBuilder,
};

// ---------------------------------------------------------------------------
// Marcado: **b**  ***bi***  *i*  __u__  ==mark==  URL  "- " / "1. " / tabulaciones
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub mark: bool,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Plain,
    Bullet,
    Num(String),
}

#[derive(Clone, Debug)]
pub struct Line {
    pub level: usize,
    pub kind: Kind,
    pub spans: Vec<Span>,
}

const PH: char = '\u{E000}';

fn extract_links(raw: &str) -> (String, Vec<String>) {
    let c: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut links = vec![];
    let mut i = 0;
    let is_stop = |ch: char| ch.is_whitespace() || ch == '<' || ch == '*' || ch == '_' || ch == '=';
    let is_deco = |ch: char| ch == '*' || ch == '_' || ch == '=';
    while i < c.len() {
        let rest: String = c[i..c.len().min(i + 8)].iter().collect();
        let scheme = if rest.starts_with("https://") {
            8
        } else if rest.starts_with("http://") {
            7
        } else {
            0
        };
        if scheme > 0 && i + scheme < c.len() && !is_stop(c[i + scheme]) {
            let mut j = i + scheme;
            while j < c.len() && !is_stop(c[j]) {
                j += 1;
            }
            loop {
                let mut k = j;
                while k < c.len() && is_deco(c[k]) {
                    k += 1;
                }
                if k > j && k < c.len() && !is_stop(c[k]) {
                    while k < c.len() && !is_stop(c[k]) {
                        k += 1;
                    }
                    j = k;
                } else {
                    break;
                }
            }
            let mut end = j;
            while end > i && ".,;:!?".contains(c[end - 1]) {
                end -= 1;
            }
            let url: String = c[i..end].iter().collect();
            let punct: String = c[end..j].iter().collect();
            out.push(PH);
            out.push('L');
            out.push_str(&links.len().to_string());
            out.push(PH);
            out.push_str(&punct);
            links.push(url);
            i = j;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    (out, links)
}

fn find_seq(c: &[char], from: usize, pat: &[char]) -> Option<usize> {
    if pat.is_empty() || c.len() < pat.len() {
        return None;
    }
    let mut i = from;
    while i + pat.len() <= c.len() {
        if &c[i..i + pat.len()] == pat {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_inline(c: &[char], base: &Span, out: &mut Vec<Span>) {
    let mut buf = String::new();
    let flush = |buf: &mut String, out: &mut Vec<Span>, base: &Span| {
        if !buf.is_empty() {
            let mut sp = base.clone();
            sp.text = std::mem::take(buf);
            out.push(sp);
        }
    };
    let mut i = 0;
    while i < c.len() {
        let mut matched = false;
        // (delimitador, aplicar)
        let tries: [(&str, u8); 4] = [("***", 0), ("**", 1), ("__", 2), ("==", 3)];
        for (d, k) in tries {
            let dc: Vec<char> = d.chars().collect();
            if c[i..].starts_with(&dc) {
                if let Some(j) = find_seq(c, i + dc.len() + 1, &dc) {
                    // al menos un carácter dentro
                    flush(&mut buf, out, base);
                    let mut nb = base.clone();
                    match k {
                        0 => {
                            nb.bold = true;
                            nb.italic = true;
                        }
                        1 => nb.bold = true,
                        2 => nb.underline = true,
                        _ => nb.mark = true,
                    }
                    parse_inline(&c[i + dc.len()..j], &nb, out);
                    i = j + dc.len();
                    matched = true;
                    break;
                }
            }
        }
        if matched {
            continue;
        }
        if c[i] == '*' && (i == 0 || c[i - 1] != '*') {
            if let Some(off) = c[i + 1..].iter().position(|&x| x == '*') {
                let j = i + 1 + off;
                if j > i + 1 && (j + 1 >= c.len() || c[j + 1] != '*') {
                    flush(&mut buf, out, base);
                    let mut nb = base.clone();
                    nb.italic = true;
                    parse_inline(&c[i + 1..j], &nb, out);
                    i = j + 1;
                    continue;
                }
            }
        }
        buf.push(c[i]);
        i += 1;
    }
    flush(&mut buf, out, base);
}

fn expand_links(spans: Vec<Span>, links: &[String]) -> Vec<Span> {
    let mut out = vec![];
    for sp in spans {
        if !sp.text.contains(PH) {
            out.push(sp);
            continue;
        }
        let chars: Vec<char> = sp.text.chars().collect();
        let mut buf = String::new();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == PH && i + 1 < chars.len() && chars[i + 1] == 'L' {
                if let Some(e) = chars[i + 2..].iter().position(|&x| x == PH) {
                    let idx: String = chars[i + 2..i + 2 + e].iter().collect();
                    if let Ok(n) = idx.parse::<usize>() {
                        if !buf.is_empty() {
                            let mut s2 = sp.clone();
                            s2.text = std::mem::take(&mut buf);
                            out.push(s2);
                        }
                        let mut s2 = sp.clone();
                        s2.text = links.get(n).cloned().unwrap_or_default();
                        s2.link = links.get(n).cloned();
                        out.push(s2);
                        i += 2 + e + 1;
                        continue;
                    }
                }
            }
            buf.push(chars[i]);
            i += 1;
        }
        if !buf.is_empty() {
            let mut s2 = sp.clone();
            s2.text = buf;
            out.push(s2);
        }
    }
    out
}

pub fn parse_markup(raw: &str) -> Vec<Line> {
    if raw.is_empty() {
        return vec![];
    }
    let (txt_s, links) = extract_links(raw);
    txt_s
        .split('\n')
        .map(|line| {
            let rest_start = line
                .find(|ch: char| ch != '\t' && ch != ' ')
                .unwrap_or(line.len());
            let indent = &line[..rest_start];
            let rest = &line[rest_start..];
            let tabs = indent.chars().filter(|&c| c == '\t').count();
            let spaces = indent.chars().filter(|&c| c == ' ').count();
            let level = (tabs + spaces / 2).min(6);
            let (kind, body) = if let Some(b) = rest
                .strip_prefix('-')
                .filter(|b| b.starts_with(char::is_whitespace))
            {
                (Kind::Bullet, b.trim_start().to_string())
            } else {
                let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                let after = &rest[digits.len()..];
                if !digits.is_empty()
                    && after.starts_with('.')
                    && after[1..].starts_with(char::is_whitespace)
                {
                    (
                        Kind::Num(format!("{}.", digits)),
                        after[1..].trim_start().to_string(),
                    )
                } else {
                    (Kind::Plain, rest.to_string())
                }
            };
            let chars: Vec<char> = body.chars().collect();
            let mut spans = vec![];
            parse_inline(&chars, &Span::default(), &mut spans);
            Line {
                level,
                kind,
                spans: expand_links(spans, &links),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Dibujo del texto de una nota
// ---------------------------------------------------------------------------

fn span_text(sp: &Span, size: f32, fg: Color32) -> RichText {
    let mut rt = RichText::new(&sp.text).size(size).color(fg);
    if sp.bold || sp.link.is_some() {
        rt = rt.family(bold_family());
    }
    if sp.italic {
        rt = rt.italics();
    }
    if sp.underline || sp.link.is_some() {
        rt = rt.underline();
    }
    if sp.mark {
        rt = rt.background_color(Color32::from_black_alpha(38));
    }
    rt
}

fn spans_wrapped(ui: &mut Ui, spans: &[Span], size: f32, fg: Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
        ui.spacing_mut().interact_size.y = 0.0;
        for sp in spans {
            if let Some(url) = &sp.link {
                let r = ui.add(
                    egui::Label::new(span_text(sp, size, fg))
                        .sense(Sense::click())
                        .selectable(false),
                );
                if r.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if r.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url.clone()));
                }
            } else {
                ui.add(egui::Label::new(span_text(sp, size, fg)).selectable(false));
            }
        }
    });
}

pub fn draw_markup(ui: &mut Ui, lines: &[Line], size: f32, fg: Color32) {
    ui.spacing_mut().item_spacing.y = 3.0;
    ui.spacing_mut().interact_size.y = 0.0;
    for l in lines {
        if l.spans.is_empty() && l.kind == Kind::Plain {
            ui.allocate_space(vec2(1.0, size * 1.35));
            continue;
        }
        let pad = l.level as f32 * 18.0;
        match &l.kind {
            Kind::Plain => {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(pad);
                    spans_wrapped(ui, &l.spans, size, fg);
                });
            }
            k => {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add_space(pad);
                    match k {
                        Kind::Bullet => {
                            let (r, _) =
                                ui.allocate_exact_size(vec2(6.0, size * 1.35), Sense::hover());
                            let c = pos2(r.center().x, r.top() + size * 0.68);
                            let col = alpha(fg, 0.75);
                            match l.level.min(2) {
                                0 => {
                                    ui.painter().circle_filled(c, 3.0, col);
                                }
                                1 => {
                                    ui.painter().circle_stroke(c, 2.6, Stroke::new(1.5, col));
                                }
                                _ => {
                                    ui.painter().rect_filled(
                                        Rect::from_center_size(c, vec2(5.0, 5.0)),
                                        CornerRadius::same(1),
                                        col,
                                    );
                                }
                            }
                        }
                        Kind::Num(n) => {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(n)
                                        .size(size)
                                        .color(alpha(fg, 0.85))
                                        .family(bold_family()),
                                )
                                .selectable(false),
                            );
                        }
                        Kind::Plain => {}
                    }
                    ui.vertical(|ui| spans_wrapped(ui, &l.spans, size, fg));
                });
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

fn note_date(lang: i18n::Lang, iso: &str) -> String {
    use chrono::{DateTime, Datelike, Local};
    if let Ok(d) = DateTime::parse_from_rfc3339(iso) {
        let d = d.with_timezone(&Local);
        return i18n::fmt_locale_date(lang, d.year(), d.month(), d.day());
    }
    iso.chars().take(10).collect()
}

fn note_colors(key: &str) -> (Color32, Color32) {
    let (bg, fg) = note_color(key);
    (
        Color32::from_rgb(bg[0], bg[1], bg[2]),
        Color32::from_rgb(fg[0], fg[1], fg[2]),
    )
}

fn note_btn(ui: &mut Ui, icon: Icon, fg: Color32, on: bool, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), Color32::from_black_alpha(26));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let a = if on || resp.hovered() { 1.0 } else { 0.55 };
    paint_icon(ui, icon, rect, 15.0, alpha(fg, a));
    resp
}

fn linked_task<'a>(s: &'a State, n: &Note) -> Option<&'a Task> {
    s.tasks
        .iter()
        .find(|t| t.id == n.task_id || t.note_id == n.id)
}

fn task_chip(ui: &mut Ui, title: &str, fg: Color32) -> egui::Response {
    let maxw = ui.available_width();
    let g = ui.painter().layout_no_wrap(
        format!("📌 {}", title),
        FontId::new(11.5, bold_family()),
        fg,
    );
    let w = (g.size().x + 18.0).min(maxw);
    let (r, resp) = ui.allocate_exact_size(vec2(w, g.size().y + 8.0), Sense::click());
    ui.painter().rect_filled(
        r,
        CornerRadius::same(7),
        Color32::from_black_alpha(if resp.hovered() { 46 } else { 28 }),
    );
    let clip = Rect::from_min_max(
        pos2(r.left() + 9.0, r.top()),
        pos2(r.right() - 9.0, r.bottom()),
    );
    ui.painter().with_clip_rect(clip).galley(
        pos2(r.left() + 9.0, r.center().y - g.size().y / 2.0),
        g,
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

// ---------------------------------------------------------------------------
// Página
// ---------------------------------------------------------------------------

const GAP: f32 = 16.0;
const MIN_COL: f32 = 230.0;
const MAX_H: f32 = 235.0;
const MIN_H: f32 = 155.0;

pub fn notes_page(ui: &mut Ui, s: &State, v: &mut View) {
    let lang = s.lang();

    // barra: filtro + nueva nota
    {
        let mut opts = vec![
            DdOpt::new("", s.t("all")),
            DdOpt::new("__general", s.t("general")),
        ];
        for m in &s.mods {
            opts.push(DdOpt::with_dot(
                m.code.clone(),
                format!("{} · {}", m.code, m.name),
                hex_to_color(&m.color),
            ));
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add(
                egui::Label::new(txt(format!("{}:", s.entity_singular()), 14.0, MU))
                    .selectable(false),
            );
            dropdown(
                ui,
                "nf-filter",
                &mut v.nf,
                &opts,
                DdStyle {
                    min_w: Some(170.0),
                    ..Default::default()
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, Some(Icon::Plus), s.t("new_note"), BKind::Primary).clicked() {
                    v.acts.push(Act::NewNote);
                }
            });
        });
        ui.add_space(22.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::ZERO, border());
        ui.add_space(26.0);
    }

    let mut notes: Vec<&Note> = s
        .notes
        .iter()
        .filter(|n| {
            v.nf.is_empty()
                || if v.nf == "__general" {
                    n.m.is_empty()
                } else {
                    n.m == v.nf
                }
        })
        .collect();
    notes.sort_by(|a, b| b.pin.cmp(&a.pin).then(b.updated.cmp(&a.updated)));

    if notes.is_empty() {
        ui.add_space(48.0);
        let msg = format!(
            "{}{}{}",
            s.t("no_notes_prefix"),
            if v.nf.is_empty() {
                ""
            } else {
                s.t("no_notes_filter")
            },
            s.t("no_notes_suffix")
        );
        ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(txt(msg, 14.0, MU)).selectable(false));
        });
        return;
    }

    let total_w = ui.available_width();
    let cols = (((total_w + GAP) / (MIN_COL + GAP)).floor() as usize).max(1);
    let w = (total_w - GAP * (cols as f32 - 1.0)) / cols as f32;
    let left = ui.cursor().min.x;
    let mut y = ui.cursor().min.y;
    let y0 = y;

    for chunk in notes.chunks(cols) {
        let mut row_h: f32 = 0.0;
        for (ci, n) in chunk.iter().enumerate() {
            let x = left + ci as f32 * (w + GAP);
            let h = note_card(ui, s, v, n, pos2(x, y), w, lang);
            row_h = row_h.max(h);
        }
        y += row_h + GAP;
    }
    ui.allocate_space(vec2(total_w, (y - GAP - y0).max(0.0)));
}

fn note_card(
    ui: &mut Ui,
    s: &State,
    v: &mut View,
    n: &Note,
    pos: egui::Pos2,
    w: f32,
    lang: i18n::Lang,
) -> f32 {
    let (bg, fg) = note_colors(&n.color);
    let hkey = Id::unique(("note-h", &n.id));
    let prev_h: f32 = ui.ctx().data(|d| d.get_temp(hkey)).unwrap_or(MAX_H);

    // zona clicable (altura de la pasada anterior), registrada ANTES que los botones
    let hit = Rect::from_min_size(pos, vec2(w, prev_h));
    let card_resp = ui.interact(hit, Id::unique(("note-card", &n.id)), Sense::click());

    let slot = ui.painter().add(Shape::Noop);
    let inner = Rect::from_min_size(pos2(pos.x + 16.0, pos.y + 14.0), vec2(w - 32.0, 3000.0));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(("note-c", &n.id))
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(
        Rect::from_min_max(pos, pos2(pos.x + w, pos.y + MAX_H - 24.0)).intersect(ui.clip_rect()),
    );
    child.spacing_mut().item_spacing = vec2(6.0, 6.0);

    let tk = linked_task(s, n);
    // fila superior
    child.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let name = if n.m.is_empty() {
            s.t("general").to_string()
        } else {
            n.m.clone()
        };
        let g = ui
            .painter()
            .layout_no_wrap(name, FontId::new(11.0, bold_family()), fg);
        let (r, _) =
            ui.allocate_exact_size(vec2(g.size().x + 18.0, g.size().y + 4.0), Sense::hover());
        ui.painter()
            .rect_filled(r, CornerRadius::same(99), Color32::from_black_alpha(26));
        ui.painter()
            .galley(pos2(r.left() + 9.0, r.center().y - g.size().y / 2.0), g, fg);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let r = note_btn(ui, Icon::Trash, fg, false, 26.0);
            tip(ui, &r, s.t("del_tip"), MU);
            if r.clicked() {
                v.acts.push(Act::DelNote(n.id.clone()));
            }
            let r = note_btn(ui, Icon::Edit, fg, false, 26.0);
            tip(ui, &r, s.t("edit"), MU);
            if r.clicked() {
                v.acts.push(Act::EditNote(n.id.clone()));
            }
            let r = note_btn(
                ui,
                if n.pin { Icon::PinFilled } else { Icon::Pin },
                fg,
                n.pin,
                26.0,
            );
            tip(ui, &r, if n.pin { s.t("unpin") } else { s.t("pin") }, MU);
            if r.clicked() {
                v.acts.push(Act::TogglePin(n.id.clone()));
            }
        });
    });
    if let Some(t) = tk {
        if task_chip(&mut child, &t.title, fg).clicked() {
            v.acts.push(Act::GoTask(t.id.clone()));
        }
    }
    if !n.title.is_empty() {
        child.add(
            egui::Label::new(btxt(&n.title, 15.0, fg))
                .wrap()
                .selectable(false),
        );
    }
    draw_markup(&mut child, &parse_markup(&n.text), 13.0, fg);

    let used = child.min_rect().height();
    let h = (used + 14.0 + 26.0).clamp(MIN_H, MAX_H);
    let card = Rect::from_min_size(pos, vec2(w, h));
    ui.ctx().data_mut(|d| d.insert_temp(hkey, h));

    // fondo + sombra
    let hov = card_resp.hovered();
    let shadow = Shadow {
        offset: [0, if hov { 14 } else { 10 }],
        blur: if hov { 34 } else { 30 },
        spread: 0,
        color: Color32::from_black_alpha(if hov { 90 } else { 64 }),
    };
    let mut shapes = vec![
        Shape::from(shadow.as_shape(card, CornerRadius::same(14))),
        Shape::rect_filled(card, CornerRadius::same(14), bg),
    ];
    if v.highlighted(&n.id) {
        shapes.push(Shape::rect_stroke(
            card.expand(1.5),
            CornerRadius::same(15),
            Stroke::new(3.0, Color32::WHITE),
            StrokeKind::Outside,
        ));
    }
    ui.painter().set(slot, Shape::Vec(shapes));

    // degradado inferior (disimula el corte)
    if used + 14.0 + 26.0 > MAX_H {
        let fr = Rect::from_min_max(
            pos2(card.left() + 8.0, card.bottom() - 34.0),
            pos2(card.right() - 8.0, card.bottom() - 1.5),
        );
        let mut m = egui::epaint::Mesh::default();
        m.colored_vertex(fr.left_top(), Color32::TRANSPARENT);
        m.colored_vertex(fr.right_top(), Color32::TRANSPARENT);
        m.colored_vertex(pos2(fr.right(), fr.top() + fr.height() * 0.78), bg);
        m.colored_vertex(pos2(fr.left(), fr.top() + fr.height() * 0.78), bg);
        m.colored_vertex(fr.right_bottom(), bg);
        m.colored_vertex(fr.left_bottom(), bg);
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        m.add_triangle(3, 2, 4);
        m.add_triangle(3, 4, 5);
        ui.painter().add(Shape::mesh(m));
    }
    ui.painter().text(
        pos2(card.right() - 14.0, card.bottom() - 8.0),
        Align2::RIGHT_BOTTOM,
        note_date(lang, &n.updated),
        FontId::new(10.5, egui::FontFamily::Proportional),
        alpha(fg, 0.6),
    );

    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if card_resp.clicked()
        && !v.acts.iter().any(|a| {
            matches!(
                a,
                Act::DelNote(_) | Act::EditNote(_) | Act::TogglePin(_) | Act::GoTask(_)
            )
        })
    {
        v.acts.push(Act::OpenPreview(n.id.clone()));
    }
    if v.scroll_to.as_deref() == Some(n.id.as_str()) {
        ui.scroll_to_rect(card, Some(Align::Center));
        v.scroll_to = None;
    }
    h
}

// ---------------------------------------------------------------------------
// Vista previa cuadrada
// ---------------------------------------------------------------------------

pub fn preview_modal(ctx: &egui::Context, s: &State, v: &mut View) {
    let lang = s.lang();
    let id = match &v.preview {
        Some(i) => i.clone(),
        None => return,
    };
    let n = match s.notes.iter().find(|n| n.id == id) {
        Some(n) => n,
        None => {
            v.preview = None;
            return;
        }
    };
    let (bg, fg) = note_colors(&n.color);
    let screen = ctx.content_rect();
    let side = (screen.width() * 0.58)
        .clamp(320.0, 520.0)
        .min(screen.height() - 40.0)
        .max(260.0);
    let blocked =
        v.form.is_some() || v.alert.is_some() || v.confirm.is_some() || popup_owner(ctx).is_some();

    let bd = backdrop(ctx, "prev-backdrop", Order::Middle, 184);
    let mut close = false;
    let mut then: Option<Act> = None;
    let lines = parse_markup(&n.text);
    let tk = linked_task(s, n);

    Area::new(Id::unique("prev-card"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(bg)
                .corner_radius(18)
                .shadow(Shadow {
                    offset: [0, 28],
                    blur: 70,
                    spread: 0,
                    color: Color32::from_black_alpha(140),
                })
                .inner_margin(Margin {
                    left: 22,
                    right: 22,
                    top: 20,
                    bottom: 16,
                })
                .show(ui, |ui| {
                    ui.set_width(side - 44.0);
                    ui.set_min_height(side - 36.0);
                    let top0 = ui.cursor().top();
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    ui.horizontal(|ui| {
                        let name = if n.m.is_empty() {
                            s.t("general").to_string()
                        } else {
                            n.m.clone()
                        };
                        let g =
                            ui.painter()
                                .layout_no_wrap(name, FontId::new(11.0, bold_family()), fg);
                        let (r, _) = ui.allocate_exact_size(
                            vec2(g.size().x + 18.0, g.size().y + 4.0),
                            Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            r,
                            CornerRadius::same(99),
                            Color32::from_black_alpha(26),
                        );
                        ui.painter().galley(
                            pos2(r.left() + 9.0, r.center().y - g.size().y / 2.0),
                            g,
                            fg,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            if note_btn(ui, Icon::X, fg, false, 26.0).clicked() {
                                close = true;
                            }
                            if note_btn(ui, Icon::Trash, fg, false, 26.0).clicked() {
                                close = true;
                                then = Some(Act::DelNote(n.id.clone()));
                            }
                            if note_btn(ui, Icon::Edit, fg, false, 26.0).clicked() {
                                close = true;
                                then = Some(Act::EditNote(n.id.clone()));
                            }
                            if note_btn(
                                ui,
                                if n.pin { Icon::PinFilled } else { Icon::Pin },
                                fg,
                                n.pin,
                                26.0,
                            )
                            .clicked()
                            {
                                then = Some(Act::TogglePin(n.id.clone()));
                            }
                        });
                    });
                    if let Some(t) = tk {
                        if task_chip(ui, &t.title, fg).clicked() {
                            close = true;
                            then = Some(Act::GoTask(t.id.clone()));
                        }
                    }
                    if !n.title.is_empty() {
                        ui.add(
                            egui::Label::new(btxt(&n.title, 18.0, fg))
                                .wrap()
                                .selectable(false),
                        );
                        ui.add_space(4.0);
                    }
                    let used = ui.cursor().top() - top0;
                    let rem = (side - 36.0 - used - 30.0).max(60.0);
                    egui::ScrollArea::vertical()
                        .max_height(rem)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width() - 6.0);
                            draw_markup(ui, &lines, 14.0, fg);
                        });
                    ui.add_space(6.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(txt(
                                note_date(lang, &n.updated),
                                10.5,
                                alpha(fg, 0.6),
                            ))
                            .selectable(false),
                        );
                    });
                });
        });

    if !blocked {
        let esc = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if esc || bd {
            close = true;
        }
    }
    if let Some(a) = then {
        v.acts.push(a);
    }
    if close {
        v.preview = None;
    }
}
