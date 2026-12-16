//! Widgets propios: botones, desplegable, número −/+, selector de fecha/hora, color, tabla, barras…
//! (equivalente a ui-controls.js + las reglas de style.css).

use crate::i18n::{self, Lang};
use crate::model::{self, pad_ymd};
use crate::theme::*;
use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use egui::{
    pos2, vec2, Align, Align2, Area, Color32, Context, CornerRadius, FontId, Frame, Id, Key,
    Layout, Margin, Modifiers, Order, Rect, Response, Sense, Shadow, Shape, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, Vec2,
};

pub const R9: u8 = 9;

// ===========================================================================
// Texto y tooltips
// ===========================================================================

pub fn label(ui: &mut Ui, text: egui::RichText) -> Response {
    ui.add(
        egui::Label::new(text)
            .wrap_mode(egui::TextWrapMode::Extend)
            .selectable(false),
    )
}

pub fn label_trunc(ui: &mut Ui, text: egui::RichText) -> Response {
    ui.add(egui::Label::new(text).truncate().selectable(false))
}

/// Tooltip propio (fondo tarjeta + barra lateral de color), equivale a #tip
pub fn tip(ui: &Ui, resp: &Response, text: &str, color: Color32) {
    if !text.is_empty() && resp.hovered() {
        show_tip(ui.ctx(), text, color);
    }
}

pub fn show_tip(ctx: &Context, text: &str, color: Color32) {
    let Some(p) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let id = Id::unique("krono-tip");
    let screen = ctx.content_rect();
    let last = ctx
        .memory(|m| m.area_rect(id))
        .map(|r| r.size())
        .unwrap_or(vec2(120.0, 28.0));
    let mut x = p.x + 14.0;
    let mut y = p.y + 14.0;
    if x + last.x > screen.right() - 8.0 {
        x = p.x - last.x - 14.0;
    }
    if y + last.y > screen.bottom() - 8.0 {
        y = p.y - last.y - 14.0;
    }
    Area::new(id)
        .order(Order::Tooltip)
        .fixed_pos(pos2(x.max(8.0), y.max(8.0)))
        .interactable(false)
        .show(ctx, |ui| {
            let resp = Frame::new()
                .fill(CARD)
                .corner_radius(8)
                .inner_margin(Margin {
                    left: 13,
                    right: 10,
                    top: 6,
                    bottom: 6,
                })
                .shadow(Shadow {
                    offset: [0, 6],
                    blur: 20,
                    spread: 0,
                    color: Color32::from_black_alpha(115),
                })
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(btxt(text, 12.0, TX))
                            .wrap_mode(egui::TextWrapMode::Extend),
                    );
                });
            let r = resp.response.rect;
            ui.painter().rect_filled(
                Rect::from_min_max(r.min, pos2(r.min.x + 3.0, r.max.y)),
                CornerRadius {
                    nw: 8,
                    sw: 8,
                    ne: 0,
                    se: 0,
                },
                color,
            );
        });
}

// ===========================================================================
// Botones
// ===========================================================================

#[derive(Clone, Copy, PartialEq)]
pub enum BKind {
    Normal,
    Primary,
    Danger,
    Ghost,
}

pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, kind: BKind) -> Response {
    button_c(ui, icon, text, kind, None, None)
}

/// Botón general. `color` fuerza el color del texto/icono; `min_w` ancho mínimo.
pub fn button_c(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    kind: BKind,
    color: Option<Color32>,
    min_w: Option<f32>,
) -> Response {
    let bold = matches!(kind, BKind::Primary | BKind::Danger);
    let base_col = color.unwrap_or(match kind {
        BKind::Primary => BG,
        BKind::Danger => Color32::from_rgb(0xf8, 0x71, 0x71),
        _ => TX,
    });
    let font = FontId::new(
        14.0,
        if bold {
            bold_family()
        } else {
            egui::FontFamily::Proportional
        },
    );
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, base_col);
    let icon_w = if icon.is_some() {
        15.0 + if text.is_empty() { 0.0 } else { 6.0 }
    } else {
        0.0
    };
    let pad = if kind == BKind::Ghost && text.is_empty() {
        vec2(6.0, 6.0)
    } else {
        vec2(12.0, 8.0)
    };
    let mut size = vec2(
        galley.size().x + icon_w + pad.x * 2.0,
        (galley.size().y.max(17.0)) + pad.y * 2.0,
    );
    if let Some(w) = min_w {
        size.x = size.x.max(w);
    }
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hov = resp.hovered();
        let bg = match kind {
            BKind::Normal => {
                if hov {
                    fill_hover()
                } else {
                    fill()
                }
            }
            BKind::Primary => {
                if hov {
                    Color32::WHITE
                } else {
                    TX
                }
            }
            BKind::Danger => {
                if hov {
                    Color32::from_rgba_unmultiplied(239, 68, 68, 61)
                } else {
                    Color32::from_rgba_unmultiplied(239, 68, 68, 36)
                }
            }
            BKind::Ghost => {
                if hov {
                    fill()
                } else {
                    Color32::TRANSPARENT
                }
            }
        };
        ui.painter().rect_filled(rect, CornerRadius::same(R9), bg);
        let total = icon_w + galley.size().x;
        let mut x = rect.center().x - total / 2.0;
        if let Some(ic) = icon {
            paint_icon(
                ui,
                ic,
                Rect::from_min_size(pos2(x, rect.center().y - 7.5), Vec2::splat(15.0)),
                15.0,
                base_col,
            );
            x += icon_w;
        }
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            base_col,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Botón sólo-icono (.icon-btn): MU, hover → rojo (o TX si `edit`)
pub fn icon_btn(ui: &mut Ui, icon: Icon, edit_style: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(27.0, 27.0), Sense::click());
    let hov = resp.hovered();
    if hov {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), fill());
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let col = if hov {
        if edit_style {
            TX
        } else {
            BA
        }
    } else {
        MU
    };
    paint_icon(ui, icon, rect, 15.0, col);
    resp
}

/// Control segmentado (Todas / Injustificadas / Justificadas). Devuelve el índice pulsado.
pub fn seg_ctrl(ui: &mut Ui, labels: &[&str], current: usize) -> Option<usize> {
    let mut out = None;
    let font = FontId::new(12.5, egui::FontFamily::Proportional);
    let bfont = FontId::new(12.5, bold_family());
    let widths: Vec<f32> = labels
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let f = if i == current {
                bfont.clone()
            } else {
                font.clone()
            };
            ui.painter().layout_no_wrap(l.to_string(), f, TX).size().x + 24.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 3.0 * (labels.len() as f32 - 1.0) + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 34.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), fill());
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, border()),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + 3.0;
    for (i, l) in labels.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(widths[i], 28.0));
        let resp = ui.interact(r, ui.scope_id().with(("seg", i)), Sense::click());
        let on = i == current;
        if on {
            ui.painter().rect_filled(
                r.translate(vec2(0.0, 2.0)).expand(1.0),
                CornerRadius::same(7),
                Color32::from_black_alpha(60),
            );
            ui.painter().rect_filled(r, CornerRadius::same(7), CARD);
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(r, CornerRadius::same(7), white(10));
        }
        let (f, c) = if on {
            (bfont.clone(), TX)
        } else if resp.hovered() {
            (font.clone(), TX)
        } else {
            (font.clone(), MU)
        };
        ui.painter()
            .text(r.center(), Align2::CENTER_CENTER, l, f, c);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            out = Some(i);
        }
        x += widths[i] + 3.0;
    }
    out
}

/// Casilla de verificación (18 px cuadrada o 22 px redonda)
pub fn checkbox(ui: &mut Ui, checked: &mut bool, round: bool) -> Response {
    let sz = if round { 22.0 } else { 18.0 };
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(sz), Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let rad = if round {
        CornerRadius::same(11)
    } else {
        CornerRadius::same(5)
    };
    let hov = resp.hovered();
    if *checked {
        let c = if round { OK } else { TX };
        ui.painter().rect_filled(rect, rad, c);
        let ck = if round {
            Color32::from_rgb(0x04, 0x13, 0x0d)
        } else {
            BG
        };
        let c0 = rect.center();
        let s = sz / 18.0;
        let pts = vec![
            c0 + vec2(-4.0, 0.2) * s,
            c0 + vec2(-1.2, 3.0) * s,
            c0 + vec2(4.2, -3.4) * s,
        ];
        ui.painter().add(Shape::line(pts, Stroke::new(2.0, ck)));
    } else {
        let bc = if hov {
            MU
        } else {
            Color32::from_rgb(0x46, 0x46, 0x4f)
        };
        ui.painter().rect_stroke(
            rect.shrink(0.75),
            rad,
            Stroke::new(1.5, bc),
            StrokeKind::Inside,
        );
    }
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Casilla con texto a su lado (label clicable)
pub fn checkbox_labeled(ui: &mut Ui, checked: &mut bool, text: &str, color: Color32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if checkbox(ui, checked, false).changed() {
            changed = true;
        }
        let r = ui.add(
            egui::Label::new(txt(text, 14.0, color))
                .sense(Sense::click())
                .selectable(false),
        );
        if r.clicked() {
            *checked = !*checked;
            changed = true;
        }
    });
    changed
}

// ===========================================================================
// Campos de texto
// ===========================================================================

pub fn text_input(ui: &mut Ui, buf: &mut String, hint: &str, width: f32) -> Response {
    let r = ui.add(
        TextEdit::singleline(buf)
            .align(egui::Align2::LEFT_CENTER)
            .hint_text(txt(hint, 14.0, PLACEHOLDER))
            .desired_width(width)
            .margin(Margin::symmetric(12, 9))
            .text_color(TX),
    );
    r
}

/// Campo de texto con semántica "change" (confirma al perder el foco o con Enter).
/// Devuelve Some(texto) sólo si cambió respecto a `current`.
pub fn text_commit(
    ui: &mut Ui,
    id: Id,
    current: &str,
    width: f32,
    hint: &str,
    cell: bool,
    center: bool,
    color: Option<Color32>,
) -> Option<String> {
    let tmp = id.with("tmp");
    let mut buf: String = ui
        .data(|d| d.get_temp(tmp))
        .unwrap_or_else(|| current.to_string());
    let mut te = TextEdit::singleline(&mut buf)
        .id(id)
        .align(egui::Align2::LEFT_CENTER)
        .hint_text(txt(hint, 14.0, PLACEHOLDER))
        .desired_width(width)
        .margin(if cell {
            Margin::symmetric(6, 5)
        } else {
            Margin::symmetric(12, 9)
        })
        .text_color(color.unwrap_or(TX));
    if center {
        te = te.align(egui::Align2::CENTER_CENTER);
    }
    if cell {
        te = te.frame(Frame::new().corner_radius(R9).fill(Color32::TRANSPARENT));
    }
    let r = ui.add(te);
    if cell && !r.has_focus() && r.hovered() {
        ui.painter()
            .rect_filled(r.rect, CornerRadius::same(R9), fill());
    }
    if r.has_focus() || r.changed() {
        ui.data_mut(|d| d.insert_temp(tmp, buf.clone()));
    }
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(tmp));
        if buf != current {
            return Some(buf);
        }
    }
    None
}

// ===========================================================================
// Popup compartido (equivale a showPopup / closePopup)
// ===========================================================================

fn pop_key() -> Id {
    Id::unique("krono-popup-owner")
}

pub fn popup_owner(ctx: &Context) -> Option<Id> {
    ctx.data(|d| d.get_temp::<Option<Id>>(pop_key())).flatten()
}

pub fn popup_set(ctx: &Context, id: Option<Id>) {
    ctx.data_mut(|d| d.insert_temp(pop_key(), id));
}

pub fn popup_is_open(ctx: &Context, id: Id) -> bool {
    popup_owner(ctx) == Some(id)
}

pub struct PopupOut {
    /// Se cerró por clic fuera (confirmar)
    pub outside: bool,
    /// Se pulsó Escape (cancelar)
    pub escape: bool,
}

/// Dibuja el popup junto a `owner`. El contenido recibe `&mut bool close`.
pub fn show_popup(
    ctx: &Context,
    owner_id: Id,
    owner_rect: Rect,
    min_width: Option<f32>,
    margin: i8,
    content: impl FnOnce(&mut Ui, &mut bool),
) -> PopupOut {
    let area_id = owner_id.with("popup-area");
    let screen = ctx.content_rect();
    let last = ctx.memory(|m| m.area_rect(area_id));
    let (w, h) = last
        .map(|r| (r.width(), r.height()))
        .unwrap_or((min_width.unwrap_or(150.0), 200.0));
    let left = owner_rect.left().min(screen.right() - w - 8.0).max(8.0);
    let mut top = owner_rect.bottom() + 6.0;
    if top + h > screen.bottom() - 8.0 {
        top = (owner_rect.top() - h - 6.0).max(8.0);
    }
    let mut close = false;
    let resp = Area::new(area_id)
        .order(Order::Tooltip)
        .fixed_pos(pos2(left, top))
        .constrain(true)
        .show(ctx, |ui| {
            Frame::new()
                .fill(CARD)
                .corner_radius(14)
                .stroke(Stroke::new(1.0, white(15)))
                .shadow(Shadow {
                    offset: [0, 20],
                    blur: 50,
                    spread: 0,
                    color: Color32::from_black_alpha(150),
                })
                .inner_margin(Margin::same(margin))
                .show(ui, |ui| {
                    if let Some(mw) = min_width {
                        ui.set_width((mw - 2.0 * margin as f32).max(20.0));
                    }
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    content(ui, &mut close);
                });
        });
    let rect = resp.response.rect;
    let mut outside = close;
    if ctx.input(|i| i.pointer.any_pressed()) {
        if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
            if !rect.contains(p) && !owner_rect.contains(p) {
                outside = true;
            }
        }
    }
    let escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    PopupOut { outside, escape }
}

// ===========================================================================
// Desplegable (select)
// ===========================================================================

#[derive(Clone)]
pub struct DdOpt {
    pub v: String,
    pub l: String,
    pub dot: Option<Color32>,
}

impl DdOpt {
    pub fn new(v: impl Into<String>, l: impl Into<String>) -> Self {
        DdOpt {
            v: v.into(),
            l: l.into(),
            dot: None,
        }
    }
    pub fn with_dot(v: impl Into<String>, l: impl Into<String>, c: Color32) -> Self {
        DdOpt {
            v: v.into(),
            l: l.into(),
            dot: Some(c),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct DdStyle {
    pub width: Option<f32>,
    pub min_w: Option<f32>,
    pub cell: bool,
    pub small: bool,
}

pub fn dropdown(
    ui: &mut Ui,
    id_src: impl std::hash::Hash + std::fmt::Debug,
    value: &mut String,
    opts: &[DdOpt],
    st: DdStyle,
) -> bool {
    let id = ui.scope_id().with(("dd", id_src));
    let ctx = ui.ctx().clone();
    let open = popup_is_open(&ctx, id);
    let sel = opts.iter().position(|o| o.v == *value);
    let fsize = if st.small { 12.0 } else { 14.0 };
    let font = FontId::new(fsize, egui::FontFamily::Proportional);
    let label_txt = sel.map(|i| opts[i].l.clone()).unwrap_or_else(|| "—".into());
    let galley =
        ui.painter()
            .layout_no_wrap(label_txt, font.clone(), if sel.is_some() { TX } else { MU });
    let dot_w = if sel.and_then(|i| opts[i].dot).is_some() {
        16.0
    } else {
        0.0
    };
    let (pad_l, pad_r) = if st.small { (8.0, 6.0) } else { (12.0, 10.0) };
    let pad_y = if st.small { 4.0 } else { 8.0 };
    let natural = pad_l + dot_w + galley.size().x + 8.0 + 14.0 + pad_r;
    let mut w = st
        .width
        .unwrap_or_else(|| natural.clamp(st.min_w.unwrap_or(130.0), 260.0));
    if st.cell {
        w = st.width.unwrap_or(ui.available_width());
    }
    let h = galley.size().y.max(17.0) + pad_y * 2.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let hov = resp.hovered() || open;
    if st.cell {
        if hov {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(R9), fill());
        }
    } else {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(R9),
            if hov { fill_hover() } else { fill() },
        );
    }
    if open || resp.has_focus() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(R9),
            focus_ring(),
            StrokeKind::Outside,
        );
    }
    // contenido
    let content_w = dot_w + galley.size().x;
    let avail = w - pad_l - pad_r - 22.0;
    let mut x = if st.cell {
        rect.center().x - content_w.min(avail) / 2.0
    } else {
        rect.left() + pad_l
    };
    if let Some(c) = sel.and_then(|i| opts[i].dot) {
        ui.painter()
            .circle_filled(pos2(x + 4.0, rect.center().y), 4.0, c);
        x += 16.0;
    }
    let clip = Rect::from_min_max(
        pos2(x, rect.top()),
        pos2((rect.right() - pad_r - 20.0).max(x), rect.bottom()),
    );
    ui.painter().with_clip_rect(clip).galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        TX,
    );
    if !st.cell || hov {
        let ic = if open { Icon::ChevUp } else { Icon::Chev };
        paint_icon(
            ui,
            ic,
            Rect::from_center_size(
                pos2(rect.right() - pad_r - 7.0, rect.center().y),
                Vec2::splat(14.0),
            ),
            14.0,
            MU,
        );
    }
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        if open {
            popup_set(&ctx, None);
        } else {
            popup_set(&ctx, Some(id));
            ctx.data_mut(|d| d.insert_temp(id.with("hl"), sel.unwrap_or(0) as i32));
        }
    }
    // abrir con teclado
    if resp.has_focus()
        && !open
        && ctx.input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowUp))
    {
        popup_set(&ctx, Some(id));
        ctx.data_mut(|d| d.insert_temp(id.with("hl"), sel.unwrap_or(0) as i32));
    }

    let mut changed = false;
    if popup_is_open(&ctx, id) && !opts.is_empty() {
        let mut hl: i32 = ctx.data(|d| d.get_temp(id.with("hl"))).unwrap_or(0);
        let mut choose: Option<usize> = None;
        let n = opts.len() as i32;
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter)
                    || i.consume_key(Modifiers::NONE, Key::Space),
            )
        });
        if down {
            hl = (hl + 1).min(n - 1);
        }
        if up {
            hl = (hl - 1).max(0);
        }
        if enter {
            choose = Some(hl.clamp(0, n - 1) as usize);
        }

        // Ancho del popup = el de la opción más larga (con tope de 300 px)
        let fpop = FontId::new(14.0, egui::FontFamily::Proportional);
        let fpop_b = FontId::new(14.0, bold_family());
        let mut max_opt_w: f32 = 0.0;
        for o in opts {
            let g1 = ui.painter().layout_no_wrap(o.l.clone(), fpop.clone(), TX);
            let g2 = ui.painter().layout_no_wrap(o.l.clone(), fpop_b.clone(), TX);
            let dot_w_o = if o.dot.is_some() { 16.0 } else { 0.0 };
            let needed = 10.0 + dot_w_o + g1.size().x.max(g2.size().x) + 33.0 + 10.0;
            max_opt_w = max_opt_w.max(needed);
        }
        let pop_w = max_opt_w.clamp(120.0, 300.0);
        let pop_inner_w = (pop_w - 8.0).max(20.0);

        let out = show_popup(&ctx, id, rect, Some(pop_w), 4, |ui, close| {
            egui::ScrollArea::vertical()
                .id_salt(id.with("dd-list"))
                .max_height(280.0)
                .auto_shrink([true, true])
                .show(ui, |ui| {
                    ui.set_width(pop_inner_w);
                    for (i, o) in opts.iter().enumerate() {
                        let (r, rr) =
                            ui.allocate_exact_size(vec2(pop_inner_w, 34.0), Sense::click());
                        if rr.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                            hl = i as i32;
                        }
                        if hl == i as i32 {
                            ui.painter().rect_filled(r, CornerRadius::same(6), hover());
                        }
                        let is_sel = Some(i) == sel;
                        let mut x = r.left() + 10.0;
                        if let Some(c) = o.dot {
                            ui.painter()
                                .circle_filled(pos2(x + 4.0, r.center().y), 4.0, c);
                            x += 16.0;
                        }
                        let f = FontId::new(
                            14.0,
                            if is_sel {
                                bold_family()
                            } else {
                                egui::FontFamily::Proportional
                            },
                        );
                        let g = ui.painter().layout_no_wrap(o.l.clone(), f, TX);
                        let max_text_w = (r.right() - 30.0 - x).max(10.0);
                        let clip =
                            Rect::from_min_max(pos2(x, r.top()), pos2(x + max_text_w, r.bottom()));
                        ui.painter().with_clip_rect(clip).galley(
                            pos2(x, r.center().y - g.size().y / 2.0),
                            g,
                            TX,
                        );
                        if is_sel {
                            paint_icon(
                                ui,
                                Icon::Check,
                                Rect::from_center_size(
                                    pos2(r.right() - 17.0, r.center().y),
                                    Vec2::splat(15.0),
                                ),
                                15.0,
                                OK,
                            );
                        }
                        if rr.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if rr.clicked() {
                            choose = Some(i);
                            *close = true;
                        }
                    }
                });
        });
        ctx.data_mut(|d| d.insert_temp(id.with("hl"), hl));
        if let Some(i) = choose {
            popup_set(&ctx, None);
            if Some(i) != sel {
                *value = opts[i].v.clone();
                changed = true;
            }
        } else if out.escape || out.outside {
            popup_set(&ctx, None);
        }
    }
    changed
}

// ===========================================================================
// Número con − / +
// ===========================================================================

#[derive(Clone, Copy, PartialEq)]
pub enum NumEv {
    None,
    Editing,
    Commit,
}

#[derive(Clone, Copy)]
pub struct NumOpts {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub width: f32,
    pub compact: bool,
    pub hint: &'static str,
}

pub fn number_box(ui: &mut Ui, id: Id, buf: &mut String, o: NumOpts) -> NumEv {
    let h = if o.compact { 30.0 } else { 34.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(o.width, h), Sense::hover());
    let hov = ui.rect_contains_pointer(rect);
    let focused = ui.memory(|m| m.has_focus(id));
    let bw = if o.compact { 22.0 } else { 26.0 };
    let show_btn = !o.compact || hov || focused;
    if !o.compact {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(R9),
            if hov || focused { white(20) } else { fill() },
        );
    } else if hov || focused {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(R9), fill());
    }
    if focused {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(R9),
            focus_ring(),
            StrokeKind::Outside,
        );
    }
    let mut ev = NumEv::None;
    let step_btn = |ui: &mut Ui, r: Rect, icon: Icon, sid: &str| -> bool {
        let resp = ui.interact(r, id.with(sid), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::ZERO, hover());
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        paint_icon(ui, icon, r, 13.0, if resp.hovered() { TX } else { MU });
        resp.clicked()
    };
    let lr = Rect::from_min_size(rect.min, vec2(bw, h));
    let rr = Rect::from_min_max(pos2(rect.right() - bw, rect.top()), rect.max);
    let mut delta = 0.0;
    if show_btn {
        if step_btn(ui, lr, Icon::Minus, "m") {
            delta = -1.0;
        }
        if step_btn(ui, rr, Icon::Plus, "p") {
            delta = 1.0;
        }
    }
    let er = Rect::from_min_max(
        pos2(rect.left() + bw, rect.top()),
        pos2(rect.right() - bw, rect.bottom()),
    );
    let te = TextEdit::singleline(buf)
        .id(id)
        .frame(Frame::NONE)
        .align(egui::Align2::CENTER_CENTER)
        .hint_text(txt(o.hint, 14.0, PLACEHOLDER))
        .margin(Margin::symmetric(2, 6))
        .text_color(TX);
    let mut tui = ui.new_child(
        UiBuilder::new()
            .max_rect(er)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let resp = tui.add_sized(er.size(), te);
    if resp.changed() {
        ev = NumEv::Editing;
    }
    if resp.lost_focus() {
        ev = NumEv::Commit;
    }
    if delta != 0.0 {
        let step = if o.step > 0.0 { o.step } else { 1.0 };
        let cur: f64 = buf.trim().replace(',', ".").parse().unwrap_or(0.0);
        let next = model::round2(cur + delta * step).clamp(o.min, o.max);
        *buf = fmt_num(next);
        ev = NumEv::Commit;
    }
    ev
}

pub fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        let s = format!("{:.4}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Número enlazado a un valor del estado; devuelve Some(texto) al confirmar un cambio.
pub fn number_cell(ui: &mut Ui, id: Id, current: &str, o: NumOpts) -> Option<String> {
    let tmp = id.with("nbuf");
    let mut buf: String = ui
        .data(|d| d.get_temp(tmp))
        .unwrap_or_else(|| current.to_string());
    let ev = number_box(ui, id, &mut buf, o);
    match ev {
        NumEv::Editing => {
            ui.data_mut(|d| d.insert_temp(tmp, buf));
            None
        }
        NumEv::Commit => {
            ui.data_mut(|d| d.remove::<String>(tmp));
            if buf != current {
                Some(buf)
            } else {
                None
            }
        }
        NumEv::None => {
            if ui.memory(|m| m.has_focus(id)) {
                ui.data_mut(|d| d.insert_temp(tmp, buf));
            }
            None
        }
    }
}

// ===========================================================================
// Selector de color
// ===========================================================================

pub const SWATCHES: [&str; 14] = [
    "#71717a", "#ef4444", "#f97316", "#f59e0b", "#eab308", "#84cc16", "#10b981", "#14b8a6",
    "#06b6d4", "#3b82f6", "#6366f1", "#8b5cf6", "#d946ef", "#ec4899",
];

pub fn color_swatch(
    ui: &mut Ui,
    id_src: impl std::hash::Hash + std::fmt::Debug,
    value: &mut String,
    lang: Lang,
    in_cell: bool,
) -> bool {
    let id = ui.scope_id().with(("sw", id_src));
    let ctx = ui.ctx().clone();
    let open = popup_is_open(&ctx, id);
    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
    let hov = resp.hovered() || open;
    if !in_cell || hov {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(R9),
            if in_cell {
                fill()
            } else if hov {
                fill_hover()
            } else {
                fill()
            },
        );
    }
    if open {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(R9),
            focus_ring(),
            StrokeKind::Outside,
        );
    }
    let c = hex_to_color(value);
    ui.painter().circle_filled(rect.center(), 8.0, c);
    ui.painter()
        .circle_stroke(rect.center(), 9.0, Stroke::new(2.0, white(20)));
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        if open {
            popup_set(&ctx, None);
        } else {
            popup_set(&ctx, Some(id));
            ctx.data_mut(|d| {
                d.insert_temp(id.with("custom"), false);
                d.insert_temp(id.with("cval"), c);
            });
        }
    }
    let mut changed = false;
    if popup_is_open(&ctx, id) {
        let custom: bool = ctx.data(|d| d.get_temp(id.with("custom"))).unwrap_or(false);
        let mut cval: Color32 = ctx.data(|d| d.get_temp(id.with("cval"))).unwrap_or(c);
        let mut picked: Option<String> = None;
        let mut go_custom = false;
        let mut finish_custom = false;
        let out = show_popup(&ctx, id, rect, None, 12, |ui, close| {
            if !custom {
                let (grid_rect, _) = ui.allocate_exact_size(
                    vec2(7.0 * 26.0 + 6.0 * 8.0, 2.0 * 26.0 + 8.0),
                    Sense::hover(),
                );
                for (i, sw) in SWATCHES.iter().enumerate() {
                    let (cx, cy) = (i % 7, i / 7);
                    let r = Rect::from_min_size(
                        grid_rect.min + vec2(cx as f32 * 34.0, cy as f32 * 34.0),
                        Vec2::splat(26.0),
                    );
                    let rr = ui.interact(r, id.with(("s", i)), Sense::click());
                    let col = hex_to_color(sw);
                    let rad = if rr.hovered() { 14.5 } else { 13.0 };
                    ui.painter().circle_filled(r.center(), rad, col);
                    if sw.eq_ignore_ascii_case(value) {
                        ui.painter()
                            .circle_stroke(r.center(), 12.0, Stroke::new(2.0, TX));
                        ui.painter()
                            .circle_stroke(r.center(), 10.0, Stroke::new(2.0, CARD));
                    }
                    if rr.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if rr.clicked() {
                        picked = Some(sw.to_string());
                        *close = true;
                    }
                }
                ui.add_space(12.0);
                let w = grid_rect.width();
                let (br, brr) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
                if brr.hovered() {
                    ui.painter().rect_filled(br, CornerRadius::same(R9), fill());
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.painter().text(
                    br.center(),
                    Align2::CENTER_CENTER,
                    i18n::t(lang, "custom_color"),
                    FontId::new(12.0, egui::FontFamily::Proportional),
                    MU,
                );
                if brr.clicked() {
                    go_custom = true;
                }
            } else {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                egui::color_picker::color_picker_color32(
                    ui,
                    &mut cval,
                    egui::color_picker::Alpha::Opaque,
                );
                ui.add_space(8.0);
                if button(ui, None, i18n::t(lang, "done_btn"), BKind::Primary).clicked() {
                    finish_custom = true;
                    *close = true;
                }
            }
        });
        if go_custom {
            ctx.data_mut(|d| d.insert_temp(id.with("custom"), true));
        }
        ctx.data_mut(|d| d.insert_temp(id.with("cval"), cval));
        if let Some(p) = picked {
            popup_set(&ctx, None);
            *value = p;
            changed = true;
        } else if finish_custom || (custom && out.outside) {
            popup_set(&ctx, None);
            let hx = color_to_hex(cval);
            if !hx.eq_ignore_ascii_case(value) {
                *value = hx;
                changed = true;
            }
        } else if out.escape || out.outside {
            popup_set(&ctx, None);
        }
    }
    changed
}

// ===========================================================================
// Selector de fecha / hora
// ===========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickKind {
    Date,
    DateTime,
    Time,
}

#[derive(Clone, Copy, Default)]
pub struct PickStyle {
    pub width: Option<f32>,
    pub cell: bool,
}

#[derive(Clone, Debug)]
struct PickState {
    date: String,
    h: i32,
    mi: i32,
    vy: i32,
    vm: i32, // 0..11
    fresh: u8,
}

pub fn fmt_pick(lang: Lang, kind: PickKind, v: &str) -> String {
    if v.is_empty() {
        return String::new();
    }
    if kind == PickKind::Time {
        return v.to_string();
    }
    let (d, t) = match v.split_once('T') {
        Some((a, b)) => (a, Some(b)),
        None => (v, None),
    };
    let parts: Vec<i32> = d.split('-').filter_map(|x| x.parse().ok()).collect();
    if parts.len() < 3 {
        return v.to_string();
    }
    let s = format!(
        "{} {} {}",
        parts[2],
        i18n::mon_s(lang)[((parts[1] - 1).rem_euclid(12)) as usize],
        parts[0]
    );
    if kind == PickKind::DateTime {
        format!("{} · {}", s, t.unwrap_or("00:00"))
    } else {
        s
    }
}

pub fn picker(
    ui: &mut Ui,
    id_src: impl std::hash::Hash + std::fmt::Debug,
    value: &mut String,
    kind: PickKind,
    lang: Lang,
    st: PickStyle,
) -> bool {
    let id = ui.scope_id().with(("pick", id_src));
    let ctx = ui.ctx().clone();
    let open = popup_is_open(&ctx, id);
    let has_date = kind != PickKind::Time;
    let has_time = kind != PickKind::Date;

    let shown = fmt_pick(lang, kind, value);
    let ph = match kind {
        PickKind::Date => i18n::t(lang, "ph_date"),
        PickKind::DateTime => i18n::t(lang, "ph_datetime"),
        PickKind::Time => i18n::t(lang, "ph_time"),
    };
    let (text, col) = if shown.is_empty() {
        (ph.to_string(), MU)
    } else {
        (shown, TX)
    };
    let fam = if st.cell {
        bold_family()
    } else {
        egui::FontFamily::Proportional
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text, FontId::new(14.0, fam), col);
    let icon_w = if st.cell { 0.0 } else { 23.0 };
    let w = st.width.unwrap_or(galley.size().x + icon_w + 24.0);
    let h = galley.size().y.max(17.0) + if st.cell { 10.0 } else { 16.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let hov = resp.hovered() || open;
    if st.cell {
        if hov {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(R9), fill());
        }
    } else {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(R9),
            if hov { fill_hover() } else { fill() },
        );
    }
    if open {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(R9),
            focus_ring(),
            StrokeKind::Outside,
        );
    }
    let total = icon_w + galley.size().x;
    let mut x = if st.cell {
        rect.center().x - total / 2.0
    } else {
        rect.left() + 12.0
    };
    if !st.cell {
        paint_icon(
            ui,
            if has_date { Icon::Cal } else { Icon::Clock },
            Rect::from_min_size(pos2(x, rect.center().y - 7.5), Vec2::splat(15.0)),
            15.0,
            MU,
        );
        x += icon_w;
    }
    let clip = Rect::from_min_max(pos2(x, rect.top()), pos2(rect.right() - 8.0, rect.bottom()));
    ui.painter().with_clip_rect(clip).galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        col,
    );
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let now = Local::now();
    let today_str = pad_ymd(now.year(), now.month0() as i32, now.day() as i32);

    let mut changed = false;
    if resp.clicked() {
        if open {
            if let Some(ps) = ctx.data(|d| d.get_temp::<PickState>(id.with("st"))) {
                let out = match kind {
                    PickKind::Date => ps.date.clone(),
                    PickKind::Time => format!("{:02}:{:02}", ps.h, ps.mi),
                    PickKind::DateTime => {
                        if ps.date.is_empty() {
                            String::new()
                        } else {
                            format!("{}T{:02}:{:02}", ps.date, ps.h, ps.mi)
                        }
                    }
                };
                if out != *value {
                    *value = out;
                    changed = true;
                }
            }
            popup_set(&ctx, None);
        } else {
            let cur = value.clone();
            let (mut date, mut h, mut mi) = (String::new(), -1, -1);
            if kind == PickKind::Time {
                let mut it = cur.split(':').map(|x| x.parse::<i32>().ok());
                h = it.next().flatten().unwrap_or(-1);
                mi = it.next().flatten().unwrap_or(-1);
            } else {
                let (d, tm) = match cur.split_once('T') {
                    Some((a, b)) => (a.to_string(), Some(b.to_string())),
                    None => (cur.clone(), None),
                };
                date = d;
                if let Some(tm) = tm {
                    let mut it = tm.split(':').map(|x| x.parse::<i32>().ok());
                    h = it.next().flatten().unwrap_or(-1);
                    mi = it.next().flatten().unwrap_or(-1);
                }
            }
            if h < 0 || mi < 0 {
                h = if kind == PickKind::Time {
                    8
                } else {
                    now.hour() as i32
                };
                mi = 0;
            }
            let (vy, vm) = {
                let p: Vec<i32> = date.split('-').filter_map(|x| x.parse().ok()).collect();
                if p.len() >= 2 {
                    (p[0], p[1] - 1)
                } else {
                    (now.year(), now.month0() as i32)
                }
            };
            popup_set(&ctx, Some(id));
            ctx.data_mut(|d| {
                d.insert_temp(
                    id.with("st"),
                    PickState {
                        date,
                        h,
                        mi,
                        vy,
                        vm,
                        fresh: 3,
                    },
                )
            });
        }
    }

    if popup_is_open(&ctx, id) {
        let mut ps: PickState = ctx
            .data(|d| d.get_temp(id.with("st")))
            .unwrap_or(PickState {
                date: String::new(),
                h: 8,
                mi: 0,
                vy: now.year(),
                vm: now.month0() as i32,
                fresh: 0,
            });
        let mut close_commit = false;
        let mut close_nocommit = false;
        let fresh_frames = ps.fresh > 0;
        if ps.fresh > 0 {
            ps.fresh -= 1;
        }

        let date_w: f32 = 252.0;
        let time_w: f32 = 120.0;
        let sep_w: f32 = 1.0;
        let mut pop_w: f32 = if has_date && has_time {
            date_w + sep_w + time_w
        } else if has_date {
            date_w
        } else {
            time_w
        };
        if has_time && !has_date {
            pop_w = pop_w.max(172.0); // espacio para Ahora + Listo
        }
        let list_h: f32 = 254.0;
        let sep_h: f32 = 278.0;

        let out = show_popup(&ctx, id, rect, Some(pop_w), 0, |ui, _close| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

                // ---------- Calendario ----------
                if has_date {
                    ui.allocate_ui_with_layout(vec2(date_w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(date_w);
                        Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
                            ui.set_width(228.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                                let (r1, p1) = ui.allocate_exact_size(vec2(27.0, 27.0), Sense::click());
                                paint_icon(ui, Icon::Left, r1, 15.0, if p1.hovered() { TX } else { MU });
                                let tw = 228.0 - 54.0;
                                let (rt, _) = ui.allocate_exact_size(vec2(tw, 27.0), Sense::hover());
                                let mname = i18n::months(lang)[ps.vm.rem_euclid(12) as usize];
                                let mut cap = mname.chars();
                                let capital: String = match cap.next() { Some(f) => f.to_uppercase().collect::<String>() + cap.as_str(), None => String::new() };
                                ui.painter().text(rt.center(), Align2::CENTER_CENTER, format!("{} {}", capital, ps.vy), FontId::new(14.0, bold_family()), TX);
                                let (r2, p2) = ui.allocate_exact_size(vec2(27.0, 27.0), Sense::click());
                                paint_icon(ui, Icon::Right, r2, 15.0, if p2.hovered() { TX } else { MU });
                                if p1.clicked() { ps.vm -= 1; if ps.vm < 0 { ps.vm = 11; ps.vy -= 1; } }
                                if p2.clicked() { ps.vm += 1; if ps.vm > 11 { ps.vm = 0; ps.vy += 1; } }
                                if p1.hovered() || p2.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                            });
                            ui.add_space(8.0);
                            let cell = (228.0 - 6.0 * 2.0) / 7.0;
                            let (grid, _) = ui.allocate_exact_size(vec2(228.0, 24.0 + 6.0 * cell + 5.0 * 2.0), Sense::hover());
                            for (i, d) in i18n::dow(lang).iter().enumerate() {
                                let c = pos2(grid.left() + i as f32 * (cell + 2.0) + cell / 2.0, grid.top() + 12.0);
                                ui.painter().text(c, Align2::CENTER_CENTER, d, FontId::new(10.5, bold_family()), MU);
                            }
                            let first = NaiveDate::from_ymd_opt(ps.vy, (ps.vm + 1) as u32, 1).unwrap_or(now.date_naive());
                            let off = first.weekday().num_days_from_monday() as i64;
                            for i in 0..42i64 {
                                let d = first + Duration::days(i - off);
                                let s = pad_ymd(d.year(), d.month0() as i32, d.day() as i32);
                                let (cx, cy) = ((i % 7) as f32, (i / 7) as f32);
                                let r = Rect::from_min_size(pos2(grid.left() + cx * (cell + 2.0), grid.top() + 24.0 + cy * (cell + 2.0)), Vec2::splat(cell));
                                let rr = ui.interact(r, id.with(("day", i)), Sense::click());
                                let out_m = d.month0() as i32 != ps.vm;
                                let is_sel = s == ps.date;
                                if is_sel {
                                    ui.painter().rect_filled(r, CornerRadius::same(7), TX);
                                } else {
                                    if rr.hovered() { ui.painter().rect_filled(r, CornerRadius::same(7), hover()); }
                                    if s == today_str {
                                        ui.painter().rect_stroke(r, CornerRadius::same(7), Stroke::new(1.0, Color32::from_rgba_unmultiplied(147, 197, 253, 153)), StrokeKind::Inside);
                                    }
                                }
                                let tc = if is_sel { BG } else if out_m { Color32::from_rgb(0x4a, 0x4a, 0x52) } else { TX };
                                let f = FontId::new(12.5, if is_sel { bold_family() } else { egui::FontFamily::Proportional });
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, d.day().to_string(), f, tc);
                                if rr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                                if rr.clicked() {
                                    ps.date = s.clone();
                                    if kind == PickKind::Date {
                                        close_commit = true;
                                    } else {
                                        ps.vy = d.year();
                                        ps.vm = d.month0() as i32;
                                    }
                                }
                            }
                        });
                    });
                }

                // ---------- Horas / Minutos ----------
                if has_time {
                    if has_date {
                        let (sr, _) = ui.allocate_exact_size(vec2(sep_w, sep_h), Sense::hover());
                        ui.painter().rect_filled(sr, CornerRadius::ZERO, border());
                    } else {
                        let side_pad = ((pop_w - time_w) / 2.0).max(0.0);
                        if side_pad > 0.0 {
                            ui.add_space(side_pad);
                        }
                    }

                    Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
                        ui.set_width(96.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
                            for col in 0..2 {
                                let n = if col == 0 { 24 } else { 60 };
                                let cur = if col == 0 { ps.h } else { ps.mi };
                                let col_w = 46.0;

                                ui.allocate_ui_with_layout(
                                    vec2(col_w, list_h),
                                    Layout::top_down(Align::Center),
                                    |ui| {
                                        ui.set_width(col_w);
                                        ui.set_height(list_h);
                                        let mut sa = egui::ScrollArea::vertical()
                                            .id_salt(id.with(("tcol", col)))
                                            .max_width(col_w)
                                            .max_height(list_h)
                                            .min_scrolled_height(list_h)
                                            .auto_shrink([false, false])
                                            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
                                        if fresh_frames {
                                            let offset = (cur as f32 * 34.0 - list_h / 2.0 + 16.0).max(0.0);
                                            sa = sa.vertical_scroll_offset(offset);
                                        }
                                        sa.show(ui, |ui| {
                                            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                                                ui.set_width(col_w);
                                                ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                                                for i in 0..n {
                                                    let (r, rr) = ui.allocate_exact_size(vec2(col_w, 32.0), Sense::click());
                                                    let is_sel = i == cur;
                                                    if is_sel {
                                                        ui.painter().rect_filled(r, CornerRadius::same(R9), TX);
                                                    } else if rr.hovered() {
                                                        ui.painter().rect_filled(r, CornerRadius::same(R9), hover());
                                                    }
                                                    let f = FontId::new(14.0, if is_sel { bold_family() } else { egui::FontFamily::Proportional });
                                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, format!("{:02}", i), f, if is_sel { BG } else { TX });
                                                    if rr.hovered() {
                                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                    }
                                                    if rr.clicked() {
                                                        if col == 0 { ps.h = i } else { ps.mi = i }
                                                        if has_date && ps.date.is_empty() {
                                                            ps.date = today_str.clone();
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                    },
                                );
                            }
                        });
                    });
                }
            });

            // ---------- Pie ----------
            let (fr, _) = ui.allocate_exact_size(vec2(pop_w, 1.0), Sense::hover());
            ui.painter().rect_filled(fr, CornerRadius::ZERO, border());
            Frame::new()
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(pop_w - 24.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let lbl = if kind == PickKind::Date {
                            i18n::t(lang, "today")
                        } else {
                            i18n::t(lang, "now")
                        };
                        if button(ui, None, lbl, BKind::Normal).clicked() {
                            if has_date {
                                ps.date = today_str.clone();
                            }
                            if kind == PickKind::Date {
                                close_commit = true;
                            } else {
                                ps.h = now.hour() as i32;
                                ps.mi = now.minute() as i32;
                                ps.vy = now.year();
                                ps.vm = now.month0() as i32;
                                ps.fresh = 3;
                            }
                        }
                        if kind != PickKind::Date {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if button(ui, None, i18n::t(lang, "done_btn"), BKind::Primary)
                                    .clicked()
                                {
                                    close_commit = true;
                                }
                            });
                        }
                    });
                });
        });

        if out.escape {
            close_nocommit = true;
        }
        if out.outside {
            close_commit = true;
        }
        if close_commit && has_date && ps.date.is_empty() {
            ps.date = today_str.clone();
        }
        ctx.data_mut(|d| d.insert_temp(id.with("st"), ps.clone()));
        if close_nocommit && !close_commit {
            popup_set(&ctx, None);
        } else if close_commit {
            popup_set(&ctx, None);
            let out = match kind {
                PickKind::Date => ps.date.clone(),
                PickKind::Time => format!("{:02}:{:02}", ps.h, ps.mi),
                PickKind::DateTime => {
                    if ps.date.is_empty() {
                        String::new()
                    } else {
                        format!("{}T{:02}:{:02}", ps.date, ps.h, ps.mi)
                    }
                }
            };
            if out != *value {
                *value = out;
                changed = true;
            }
        }
    }
    changed
}

// ===========================================================================
// Badge, pill, barra de progreso
// ===========================================================================

/// Código de módulo con punto de color (.mod-badge). Devuelve el ancho usado.
pub fn badge(ui: &mut Ui, code: &str, hex: &str, size: f32) -> Response {
    let c = hex_to_color(hex);
    let galley = ui.painter().layout_no_wrap(
        code.to_string(),
        FontId::new(size, bold_family()),
        badge_color(c),
    );
    let w = 15.0 + galley.size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, galley.size().y.max(18.0)), Sense::hover());
    ui.painter()
        .circle_filled(pos2(rect.left() + 4.0, rect.center().y), 4.0, c);
    ui.painter().galley(
        pos2(rect.left() + 15.0, rect.center().y - galley.size().y / 2.0),
        galley,
        badge_color(c),
    );
    resp
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32, size: f32, icon: Option<Icon>) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if let Some(ic) = icon {
            icon_widget(ui, ic, 15.0, color);
        }
        label(ui, btxt(text, size, color));
    })
    .response
}

pub struct Seg {
    pub w: f32, // porcentaje 0..100
    pub color: Color32,
    pub tip: String,
    pub tip_color: Color32,
    pub is_free: bool,
}

/// Barra de progreso de 8 px, segmentos redondeados en los extremos (.bar)
pub fn progress_bar(
    ui: &mut Ui,
    id_src: impl std::hash::Hash + std::fmt::Debug,
    width: f32,
    segs: &[Seg],
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 8.0), Sense::hover());
    let base = ui.scope_id().with(("bar", id_src));
    ui.painter()
        .rect_filled(rect, CornerRadius::same(4), fill());
    let nonfree: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.is_free)
        .map(|(i, _)| i)
        .collect();
    let mut x = rect.left();
    for (i, s) in segs.iter().enumerate() {
        let sw = rect.width() * (s.w / 100.0) as f32;
        if sw <= 0.0 {
            continue;
        }
        let r = Rect::from_min_max(
            pos2(x, rect.top()),
            pos2((x + sw).min(rect.right()), rect.bottom()),
        );
        x += sw;
        let resp = ui.interact(r, base.with(i), Sense::hover());
        if s.is_free {
            if resp.hovered() {
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(4),
                    mix(Color32::TRANSPARENT, MU, 0.18),
                );
            }
        } else {
            let first = nonfree.first() == Some(&i);
            let last = nonfree.last() == Some(&i);
            let rad = CornerRadius {
                nw: if first { 4 } else { 0 },
                sw: if first { 4 } else { 0 },
                ne: if last { 4 } else { 0 },
                se: if last { 4 } else { 0 },
            };
            let col = if resp.hovered() {
                mix(s.color, Color32::WHITE, 0.12)
            } else {
                s.color
            };
            ui.painter().rect_filled(r, rad, col);
        }
        tip(ui, &resp, &s.tip, s.tip_color);
    }
}

// ===========================================================================
// Tabla
// ===========================================================================

#[derive(Clone, Copy)]
pub enum W {
    Px(f32),
    Frac(f32),
    Flex(f32),
}

pub struct Table {
    pub xs: Vec<f32>,
    pub ws: Vec<f32>,
    pub left: f32,
    pub total: f32,
}

impl Table {
    pub fn new(ui: &Ui, specs: &[W], min_total: f32) -> Table {
        let total = ui.available_width().max(min_total);
        let fixed: f32 = specs
            .iter()
            .map(|s| match s {
                W::Px(p) => *p,
                W::Frac(f) => total * f,
                W::Flex(_) => 0.0,
            })
            .sum();
        let flex_sum: f32 = specs
            .iter()
            .map(|s| if let W::Flex(w) = s { *w } else { 0.0 })
            .sum();
        let rem = (total - fixed).max(40.0 * specs.len() as f32 * 0.0);
        let ws: Vec<f32> = specs
            .iter()
            .map(|s| match s {
                W::Px(p) => *p,
                W::Frac(f) => total * f,
                W::Flex(w) => (rem * w / flex_sum.max(0.0001)).max(40.0),
            })
            .collect();
        let mut xs = vec![];
        let mut x = 0.0;
        for w in &ws {
            xs.push(x);
            x += w;
        }
        Table {
            xs,
            ws,
            left: ui.cursor().min.x,
            total,
        }
    }
}

pub enum RowBg {
    None,
    /// clase hecha: degradado verde
    GradDone,
    /// clase en curso: degradado con el color del módulo
    GradNow(Color32),
    /// relleno plano de toda la fila (resaltado)
    Fill(Color32),
    /// relleno por columna
    Cells(Vec<Option<Color32>>),
}

pub struct RowOpts {
    pub min_h: f32,
    pub pad_t: f32,
    pub pad_b: f32,
    pub border: bool,
    pub border_top: Option<Color32>,
    pub hover_bg: bool,
    pub driver: Option<usize>,
    pub top_align: bool,
    pub bg: RowBg,
    pub left_bar: Option<Color32>,
    pub dim_except_last: bool,
    pub opacity: Option<f32>,
    pub pad_x: f32,
}

impl Default for RowOpts {
    fn default() -> Self {
        RowOpts {
            min_h: 0.0,
            pad_t: 14.0,
            pad_b: 14.0,
            border: true,
            border_top: None,
            hover_bg: true,
            driver: None,
            top_align: false,
            bg: RowBg::None,
            left_bar: None,
            dim_except_last: false,
            opacity: None,
            pad_x: 12.0,
        }
    }
}

/// Dibuja una fila de tabla. `f(ui, col)` rellena cada celda. Devuelve el rect de la fila.
pub fn table_row(
    ui: &mut Ui,
    tbl: &Table,
    o: &RowOpts,
    row_id: impl std::hash::Hash + std::fmt::Debug + Copy,
    mut f: impl FnMut(&mut Ui, usize),
) -> Rect {
    let top = ui.cursor().min.y;
    let left = tbl.left;
    let n = tbl.ws.len();
    let bg_slot = ui.painter().add(Shape::Noop);
    let cell_rect = |i: usize, h: f32| {
        let pl = if i == 0 { o.pad_x + 4.0 } else { o.pad_x };
        let pr = if i == n - 1 { o.pad_x + 4.0 } else { o.pad_x };
        Rect::from_min_size(
            pos2(left + tbl.xs[i] + pl, top),
            vec2((tbl.ws[i] - pl - pr).max(10.0), h),
        )
    };
    let mk = |ui: &mut Ui, r: Rect, i: usize, lay: Layout| {
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt((row_id, i))
                .max_rect(r)
                .layout(lay),
        );
        if let Some(op) = o.opacity {
            child.set_opacity(op);
        } else if o.dim_except_last && i != n - 1 {
            child.set_opacity(0.75);
        }
        child
    };
    let mut row_h = o.min_h;
    if let Some(d) = o.driver {
        let mut r = cell_rect(d, 10000.0);
        r.min.y += o.pad_t;
        let mut child = mk(ui, r, d, Layout::top_down(Align::Min));
        f(&mut child, d);
        row_h = row_h.max(child.min_rect().height() + o.pad_t + o.pad_b);
    } else if o.top_align {
        let mut hmax = 0.0f32;
        for i in 0..n {
            let mut r = cell_rect(i, 10000.0);
            r.min.y += o.pad_t;
            let mut child = mk(ui, r, i, Layout::top_down(Align::Min));
            f(&mut child, i);
            hmax = hmax.max(child.min_rect().height());
        }
        row_h = row_h.max(hmax + o.pad_t + o.pad_b);
    } else {
        row_h = row_h.max(36.0);
    }
    if !o.top_align {
        for i in 0..n {
            if Some(i) == o.driver {
                continue;
            }
            let r = cell_rect(i, row_h);
            let mut child = mk(ui, r, i, Layout::left_to_right(Align::Center));
            child.spacing_mut().item_spacing.x = 8.0;
            f(&mut child, i);
        }
    }
    let row_rect = Rect::from_min_size(pos2(left, top), vec2(tbl.total, row_h));
    let hov = o.hover_bg && ui.rect_contains_pointer(row_rect);
    let mut shapes: Vec<Shape> = vec![];
    match &o.bg {
        RowBg::None => {
            if hov {
                shapes.push(Shape::rect_filled(row_rect, CornerRadius::ZERO, white(5)));
            }
        }
        RowBg::GradDone => shapes.push(h_gradient(row_rect, alpha(OK, 0.13), alpha(OK, 0.04))),
        RowBg::GradNow(c) => {
            let mid = Rect::from_min_size(row_rect.min, vec2(row_rect.width() * 0.8, row_h));
            shapes.push(h_gradient(mid, alpha(*c, 0.18), alpha(*c, 0.0)));
        }
        RowBg::Fill(c) => shapes.push(Shape::rect_filled(row_rect, CornerRadius::ZERO, *c)),
        RowBg::Cells(cs) => {
            for (i, c) in cs.iter().enumerate() {
                if let Some(c) = c {
                    shapes.push(Shape::rect_filled(
                        Rect::from_min_size(pos2(left + tbl.xs[i], top), vec2(tbl.ws[i], row_h)),
                        CornerRadius::ZERO,
                        *c,
                    ));
                }
            }
            if hov {
                shapes.push(Shape::rect_filled(row_rect, CornerRadius::ZERO, white(5)));
            }
        }
    }
    if let Some(c) = o.left_bar {
        shapes.push(Shape::rect_filled(
            Rect::from_min_size(row_rect.min, vec2(3.0, row_h)),
            CornerRadius::ZERO,
            c,
        ));
    }
    if o.border {
        shapes.push(Shape::line_segment(
            [
                pos2(row_rect.left(), row_rect.bottom() - 0.5),
                pos2(row_rect.right(), row_rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, border()),
        ));
    }
    if let Some(c) = o.border_top {
        shapes.push(Shape::line_segment(
            [
                pos2(row_rect.left(), row_rect.top() + 0.5),
                pos2(row_rect.right(), row_rect.top() + 0.5),
            ],
            Stroke::new(1.0, c),
        ));
    }
    ui.painter().set(bg_slot, Shape::Vec(shapes));
    ui.allocate_rect(row_rect, Sense::hover());
    let gap = ui.spacing().item_spacing.y;
    ui.add_space(-gap);
    row_rect
}

pub fn h_gradient(r: Rect, a: Color32, b: Color32) -> Shape {
    let mut m = egui::epaint::Mesh::default();
    m.colored_vertex(r.left_top(), a);
    m.colored_vertex(r.right_top(), b);
    m.colored_vertex(r.right_bottom(), b);
    m.colored_vertex(r.left_bottom(), a);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    Shape::mesh(m)
}

/// Encabezado de tabla (th)
pub fn table_header(ui: &mut Ui, tbl: &Table, labels: &[(&str, Align)], pad_t: f32) {
    let o = RowOpts {
        pad_t,
        pad_b: 8.0,
        hover_bg: false,
        driver: None,
        top_align: true,
        ..Default::default()
    };
    table_row(ui, tbl, &o, "th", |ui, i| {
        let (l, a) = labels[i];
        if a == Align::Center {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(txt(l, 11.5, MU))
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .selectable(false),
                );
            });
        } else {
            ui.add(
                egui::Label::new(txt(l, 11.5, MU))
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .selectable(false),
            );
        }
    });
}

/// Título de sección (.title-icon). `right` pinta controles alineados a la derecha.
pub fn section_title(
    ui: &mut Ui,
    first: bool,
    icon: Option<Icon>,
    text: &str,
    right: impl FnOnce(&mut Ui),
) {
    if !first {
        ui.add_space(26.0);
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if let Some(ic) = icon {
            icon_widget(ui, ic, 15.0, MU);
        }
        label(ui, btxt(text, 16.0, TX));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right(ui);
        });
    });
    ui.add_space(6.0);
}
