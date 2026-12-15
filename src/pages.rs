//! Páginas: Faltas, Horario, Tareas, Ajustes
//! (equivale a js/pages/{absences,schedule,tasks,settings}.js)

use crate::app::*;
use crate::i18n;
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use chrono::{Datelike, Local, Timelike};
use egui::{
    pos2, vec2, Align, Color32, CornerRadius, FontId, Id, Layout, Rect, Response, Sense, Ui,
};
use crate::updater::{self, UpdateStatus};

// ---------------------------------------------------------------------------
// Utilidades comunes
// ---------------------------------------------------------------------------

fn mu_text(ui: &mut Ui, s: &str, size: f32) {
    ui.add(
        egui::Label::new(txt(s, size, MU))
            .wrap_mode(egui::TextWrapMode::Extend)
            .selectable(false),
    );
}

fn empty_msg(ui: &mut Ui, s: &str) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(14.0);
        mu_text(ui, s, 14.0);
    });
    ui.add_space(14.0);
}

/// Pastilla pulsable con texto (task-note-link, task-note-add, chips…)
fn small_btn(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    bg_hover: Color32,
    size: f32,
) -> Response {
    let g = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::new(size, egui::FontFamily::Proportional),
        fg,
    );
    let (r, resp) =
        ui.allocate_exact_size(vec2(g.size().x + 18.0, g.size().y + 4.0), Sense::click());
    ui.painter().rect_filled(
        r,
        CornerRadius::same(6),
        if resp.hovered() { bg_hover } else { bg },
    );
    ui.painter()
        .galley(pos2(r.left() + 9.0, r.center().y - g.size().y / 2.0), g, fg);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Mini-tarea dentro de una celda de la semana (.sem-task-mini)
fn mini_task(ui: &mut Ui, text: &str, c: Color32, exam: bool) -> Response {
    let w = ui.available_width();
    let col = if exam { BA } else { c };
    let family = if exam {
        bold_family()
    } else {
        egui::FontFamily::Proportional
    };
    let g = ui
        .painter()
        .layout_no_wrap(text.to_string(), FontId::new(11.5, family), TX);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
    let a = if resp.hovered() {
        if exam {
            0.28
        } else {
            0.28
        }
    } else if exam {
        0.18
    } else {
        0.17
    };
    ui.painter()
        .rect_filled(r, CornerRadius::same(6), alpha(col, a));
    ui.painter().rect_filled(
        Rect::from_min_size(r.min, vec2(2.5, r.height())),
        CornerRadius {
            nw: 6,
            sw: 6,
            ne: 0,
            se: 0,
        },
        col,
    );
    let clip = Rect::from_min_max(
        pos2(r.left() + 8.0, r.top()),
        pos2(r.right() - 6.0, r.bottom()),
    );
    ui.painter().with_clip_rect(clip).galley(
        pos2(r.left() + 8.0, r.center().y - g.size().y / 2.0),
        g,
        TX,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Chip de tarea en "Hoy" (.sched-task-chip)
fn sched_chip(
    ui: &mut Ui,
    title: &str,
    time: &str,
    c: Color32,
    exam: bool,
    prefix: &str,
) -> Response {
    let col = if exam { BA } else { c };
    let g1 = ui.painter().layout_no_wrap(
        format!("{} ", prefix),
        FontId::new(12.5, egui::FontFamily::Proportional),
        TX,
    );
    let g2 = ui
        .painter()
        .layout_no_wrap(title.to_string(), FontId::new(12.5, bold_family()), TX);
    let g3 = ui.painter().layout_no_wrap(
        time.to_string(),
        FontId::new(11.0, egui::FontFamily::Proportional),
        alpha(TX, 0.72),
    );
    let w = 11.0 + g1.size().x + g2.size().x + 8.0 + 5.0 + g3.size().x + 11.0;
    let h = g2.size().y + 10.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let a = if resp.hovered() {
        0.24
    } else if exam {
        0.16
    } else {
        0.15
    };
    ui.painter()
        .rect_filled(r, CornerRadius::same(8), alpha(col, a));
    ui.painter().rect_stroke(
        r,
        CornerRadius::same(8),
        egui::Stroke::new(1.0, alpha(col, if resp.hovered() { 0.45 } else { 0.30 })),
        egui::StrokeKind::Inside,
    );
    let cy = r.center().y;
    let mut x = r.left() + 11.0;
    ui.painter()
        .galley(pos2(x, cy - g1.size().y / 2.0), g1.clone(), TX);
    x += g1.size().x;
    ui.painter()
        .galley(pos2(x, cy - g2.size().y / 2.0), g2.clone(), TX);
    x += g2.size().x + 8.0;
    ui.painter().line_segment(
        [pos2(x, cy - 7.0), pos2(x, cy + 7.0)],
        egui::Stroke::new(1.0, white(31)),
    );
    x += 5.0;
    ui.painter().galley(pos2(x, cy - g3.size().y / 2.0), g3, TX);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

// ---------------------------------------------------------------------------
// FALTAS
// ---------------------------------------------------------------------------

pub fn abs_page(ui: &mut Ui, s: &State, v: &mut View) {
    let lang = s.lang();
    let lim = s.limit;

    // --- conmutador
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let cur = match v.abs_mode {
                AbsMode::All => 0,
                AbsMode::Unjust => 1,
                AbsMode::Just => 2,
            };
            if let Some(i) = seg_ctrl(ui, &[s.t("all"), s.t("unjust_full"), s.t("just_full")], cur)
            {
                v.acts.push(Act::SetAbsMode(
                    [AbsMode::All, AbsMode::Unjust, AbsMode::Just][i],
                ));
            }
        });
    });
    ui.add_space(14.0);

    // --- resumen
    let state_of = |p: f64| -> u8 {
        if lim <= 0.0 {
            return 0;
        }
        let ratio = p / lim;
        if ratio >= 0.95 || lim - p <= 0.9 {
            2
        } else if ratio >= 0.5 {
            1
        } else {
            0
        }
    };

    let mode = v.abs_mode;
    let tbl = Table::new(
        ui,
        &[
            W::Flex(1.0),
            W::Px(100.0),
            W::Px(92.0),
            W::Frac(0.40),
            W::Px(92.0),
        ],
        0.0,
    );
    table_header(
        ui,
        &tbl,
        &[
            (&s.entity_singular(), Align::Min),
            (s.t("th_abs"), Align::Min),
            ("%", Align::Min),
            (s.t("th_prog"), Align::Min),
            (s.t("th_margin"), Align::Min),
        ],
        4.0,
    );

    struct SumRow {
        code: Option<usize>,
        tot: f64,
        ha: f64,
        p: f64,
        cls: u8,
        u: f64,
        j: f64,
        rest: f64,
    }
    let mut rows: Vec<SumRow> = vec![];
    let (mut tt, mut hh, mut uu, mut jj) = (0.0, 0.0, 0.0, 0.0);
    for (i, m) in s.mods.iter().enumerate() {
        let a: Vec<&Absence> = s.abs.iter().filter(|x| x.m == m.code).collect();
        let raw_u: f64 = a.iter().filter(|x| !x.just).map(|x| x.h).sum();
        let raw_j: f64 = a.iter().filter(|x| x.just).map(|x| x.h).sum();
        let u = if mode == AbsMode::Just { 0.0 } else { raw_u };
        let j = if mode == AbsMode::Unjust { 0.0 } else { raw_j };
        let tot = round2(u + j);
        let ha = s.mod_hours(m);
        let p = if ha > 0.0 { tot / ha * 100.0 } else { 0.0 };
        let rest = round2(lim * ha / 100.0 - tot);
        tt = round2(tt + tot);
        hh = round2(hh + ha);
        uu = round2(uu + u);
        jj = round2(jj + j);
        rows.push(SumRow {
            code: Some(i),
            tot,
            ha,
            p,
            cls: state_of(p),
            u,
            j,
            rest,
        });
    }
    let gp = if hh > 0.0 { tt / hh * 100.0 } else { 0.0 };
    rows.push(SumRow {
        code: None,
        tot: tt,
        ha: hh,
        p: gp,
        cls: state_of(gp),
        u: uu,
        j: jj,
        rest: round2(lim * hh / 100.0 - tt),
    });

    let n_rows = rows.len();
    for (ri, r) in rows.iter().enumerate() {
        let is_global = r.code.is_none();
        let o = RowOpts {
            border: ri + 1 < n_rows,
            border_top: if is_global { Some(white(18)) } else { None },
            hover_bg: false,
            ..Default::default()
        };
        table_row(ui, &tbl, &o, ("sum", ri), |ui, c| match c {
            0 => {
                let resp = if let Some(i) = r.code {
                    let m = &s.mods[i];
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        badge(ui, &m.code, &m.color, 14.0);
                        label_trunc(ui, txt(&m.name, 14.0, TX));
                    })
                    .response
                } else {
                    label(ui, btxt(s.t("global"), 14.0, TX))
                };
                tip(
                    ui,
                    &resp,
                    &format!("{}: {}h", s.t("th_total"), fmt_h(r.ha)),
                    MU,
                );
            }
            1 => {
                label(ui, btxt(format!("{}h", fmt_h(r.tot)), 14.0, TX));
            }
            2 => {
                let col = if mode == AbsMode::Just && r.cls == 0 {
                    JU
                } else {
                    match r.cls {
                        0 => OK,
                        1 => WA,
                        _ => BA,
                    }
                };
                pill(ui, &format!("{:.1}%", r.p), col, 12.5, None);
            }
            3 => {
                let ha = r.ha;
                let f = |h: f64| {
                    if ha > 0.0 && lim > 0.0 {
                        h / ha * 10000.0 / lim
                    } else {
                        0.0
                    }
                };
                let wu = f(r.u).min(100.0);
                let wj = f(r.j).min(100.0 - wu).max(0.0);
                let wf = (100.0 - wu - wj).max(0.0);
                let free = round2(lim * ha / 100.0 - r.u - r.j);
                let (uc, jc) = match r.cls {
                    0 => (OK, JU),
                    1 => (WA_U, WA_J),
                    _ => (BA, BA_J),
                };
                let mut segs = vec![];
                if r.u > 0.0 {
                    segs.push(Seg {
                        w: wu as f32,
                        color: uc,
                        tip: format!("{}: {}h", s.t("unjust_full"), fmt_h(r.u)),
                        tip_color: uc,
                        is_free: false,
                    });
                }
                if r.j > 0.0 {
                    segs.push(Seg {
                        w: wj as f32,
                        color: jc,
                        tip: format!("{}: {}h", s.t("just_full"), fmt_h(r.j)),
                        tip_color: jc,
                        is_free: false,
                    });
                }
                if wf > 0.0 {
                    segs.push(Seg {
                        w: wf as f32,
                        color: MU,
                        tip: format!("{}: {}h", s.t("th_margin"), fmt_h(free.max(0.0))),
                        tip_color: MU,
                        is_free: true,
                    });
                }
                let w = ui.available_width();
                progress_bar(ui, ("sbar", ri), w, &segs);
            }
            _ => {
                label(ui, btxt(format!("{}h", fmt_h(r.rest.max(0.0))), 14.0, TX));
            }
        });
    }

    // --- historial
    section_title(ui, false, Some(Icon::Clock), s.t("full_history"), |ui| {
        let mut opts = vec![DdOpt::new("", s.t("all"))];
        for m in &s.mods {
            opts.push(DdOpt::with_dot(
                m.code.clone(),
                m.code.clone(),
                hex_to_color(&m.color),
            ));
        }
        dropdown(
            ui,
            "hist-filter",
            &mut v.hist_filter,
            &opts,
            DdStyle {
                min_w: Some(100.0),
                small: true,
                ..Default::default()
            },
        );
    });

    // formulario de alta rápida
    {
        let mod_o = mod_opts(s, false);
        let unit_o = vec![
            DdOpt::new("c", s.t("classes")),
            DdOpt::new("h", s.t("hours")),
        ];
        let total = ui.available_width();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            let add_w = 100.0;
            let fixed = 150.0 + 150.0 + 72.0 + 96.0 + 80.0 + add_w + 10.0 * 7.0;
            let note_w = (total - fixed).clamp(110.0, 220.0);
            dropdown(
                ui,
                "fm",
                &mut v.fm,
                &mod_o,
                DdStyle {
                    width: Some(150.0),
                    ..Default::default()
                },
            );
            picker(
                ui,
                "fd",
                &mut v.fd,
                PickKind::Date,
                lang,
                PickStyle {
                    width: Some(150.0),
                    cell: false,
                },
            );
            number_box(
                ui,
                Id::unique("fh-box"),
                &mut v.fh,
                NumOpts {
                    min: 0.05,
                    max: 50.0,
                    step: if v.fu == "c" { 1.0 } else { 0.5 },
                    width: 72.0,
                    compact: false,
                    hint: "",
                },
            );
            dropdown(
                ui,
                "fu",
                &mut v.fu,
                &unit_o,
                DdStyle {
                    width: Some(96.0),
                    ..Default::default()
                },
            );
            checkbox_labeled(ui, &mut v.fj, s.t("just_short"), MU);
            text_input(ui, &mut v.fnote, s.t("note_opt"), note_w);
            if button(ui, Some(Icon::Plus), s.t("add"), BKind::Primary).clicked() {
                v.acts.push(Act::AddAbs);
            }
        });
        ui.add_space(22.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::ZERO, border());
        ui.add_space(26.0);
    }

    let mut hist: Vec<&Absence> = s
        .abs
        .iter()
        .filter(|x| v.hist_filter.is_empty() || x.m == v.hist_filter)
        .filter(|x| match mode {
            AbsMode::Unjust => !x.just,
            AbsMode::Just => x.just,
            AbsMode::All => true,
        })
        .collect();
    hist.sort_by(|a, b| b.date.cmp(&a.date));
    if hist.is_empty() {
        empty_msg(ui, s.t("no_records"));
        return;
    }
    let tbl = Table::new(
        ui,
        &[
            W::Px(112.0),
            W::Px(90.0),
            W::Px(80.0),
            W::Px(125.0),
            W::Flex(1.0),
            W::Px(90.0),
        ],
        0.0,
    );
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, x) in hist.iter().enumerate() {
        let o = RowOpts {
            border: false,
            ..Default::default()
        };
        let id = x.id.clone();
        table_row(ui, &tbl, &o, ("hist", i), |ui, c| match c {
            0 => mu_text(ui, &x.date, 14.0),
            1 => {
                badge(ui, &x.m, &s.mod_color(&x.m), 14.0);
            }
            2 => {
                label(ui, btxt(format!("{}h", fmt_h(x.h)), 14.0, TX));
            }
            3 => {
                if x.just {
                    pill(ui, s.t("just_short"), OK, 12.5, Some(Icon::Check));
                } else {
                    pill(ui, s.t("unjust_short"), BA, 12.5, Some(Icon::X));
                }
            }
            4 => {
                ui.add(
                    egui::Label::new(txt(&x.note, 14.0, MU))
                        .wrap()
                        .selectable(false),
                );
            }
            _ => {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let r = icon_btn(ui, Icon::Trash, false);
                    tip(ui, &r, s.t("del_tip"), MU);
                    if r.clicked() {
                        v.acts.push(Act::DelAbs(id.clone()));
                    }
                    let r = icon_btn(ui, Icon::Edit, true);
                    tip(ui, &r, s.t("edit"), MU);
                    if r.clicked() {
                        v.acts.push(Act::EditAbs(id.clone()));
                    }
                });
            }
        });
    }
}

// ---------------------------------------------------------------------------
// HORARIO
// ---------------------------------------------------------------------------

pub fn sched_page(ui: &mut Ui, s: &State, v: &mut View) {
    let lang = s.lang();
    let now = Local::now();
    let n = (now.hour() * 60 + now.minute()) as i32;
    let dow = js_dow();
    let td = today();
    let state_at = |sl: &Slot| -> u8 {
        if n >= mins(&sl.end) {
            0 // done
        } else if n >= mins(&sl.start) {
            1 // now
        } else {
            2 // next
        }
    };

    // --- Hoy
    section_title(ui, true, Some(Icon::Cal), s.t("today"), |_| {});
    let row = s.sched_row(dow);
    if !row.iter().any(|c| !c.is_empty()) {
        empty_msg(ui, s.t("no_classes_today"));
    } else {
        let abs_today: Vec<&Absence> = s
            .abs
            .iter()
            .filter(|x| x.date == td && x.slot.is_some())
            .collect();
        let tbl = Table::new(
            ui,
            &[W::Px(125.0), W::Flex(1.0), W::Px(200.0), W::Px(210.0)],
            0.0,
        );
        let items: Vec<(usize, &String)> = row
            .iter()
            .enumerate()
            .filter(|(i, c)| !c.is_empty() && *i < s.slots.len())
            .collect();
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, code) in items {
            let slot = &s.slots[i];
            let st = state_at(slot);
            let mcol = hex_to_color(&s.mod_color(code));
            let ab = abs_today
                .iter()
                .find(|x| x.slot.as_deref() == Some(&slot.key()) && &x.m == code)
                .copied();
            let tasks = tasks_for_module_on_date(s, code, &td);
            let o = RowOpts {
                border: false,
                pad_t: 12.0,
                pad_b: 12.0,
                hover_bg: false,
                bg: match st {
                    0 => RowBg::GradDone,
                    1 => RowBg::GradNow(mcol),
                    _ => RowBg::None,
                },
                left_bar: match st {
                    0 => Some(OK),
                    1 => Some(mcol),
                    _ => None,
                },
                dim_except_last: st == 0,
                driver: Some(1),
                ..Default::default()
            };
            let mname = s.module(code).map(|m| m.name.clone()).unwrap_or_default();
            table_row(ui, &tbl, &o, ("hoy", i), |ui, c| match c {
                0 => {
                    label(ui, btxt(format!("{} – {}", slot.start, slot.end), 14.0, MU));
                }
                1 => {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            badge(ui, code, &s.mod_color(code), 14.0);
                            label_trunc(ui, txt(&mname, 14.0, TX));
                        });
                        if !tasks.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                                for tk in &tasks {
                                    let exam = tk.is_exam();
                                    let time: String = tk.due.chars().skip(11).take(5).collect();
                                    let r = sched_chip(
                                        ui,
                                        &tk.title,
                                        &time,
                                        mcol,
                                        exam,
                                        if exam { "📝" } else { "📌" },
                                    );
                                    if r.clicked() {
                                        v.acts.push(Act::GoTask(tk.id.clone()));
                                    }
                                }
                            });
                        }
                    });
                }
                2 => match st {
                    0 => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            icon_widget(ui, Icon::Check, 15.0, OK);
                            label(ui, btxt(s.t("st_done"), 12.5, OK));
                        });
                    }
                    1 => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            icon_widget(ui, Icon::Clock, 15.0, TX);
                            let rem = left(lang, (mins(&slot.end) - n) as i64 * 60_000);
                            label(
                                ui,
                                btxt(
                                    format!("{} · {} {}", s.t("st_now"), s.t("st_remaining"), rem),
                                    12.5,
                                    TX,
                                ),
                            );
                        });
                    }
                    _ => {
                        let l = left(lang, (mins(&slot.start) - n) as i64 * 60_000);
                        mu_text(ui, &format!("{} {}", s.t("st_starts_in"), l), 12.5);
                    }
                },
                _ => {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if let Some(ab) = ab {
                            let r = icon_btn(ui, Icon::Trash, false);
                            tip(ui, &r, s.t("del_tip"), MU);
                            if r.clicked() {
                                v.acts.push(Act::DelAbs(ab.id.clone()));
                            }
                            if ab.just {
                                pill(ui, s.t("st_abs_just"), OK, 12.5, Some(Icon::Check));
                            } else {
                                pill(ui, s.t("st_abs"), BA, 12.5, Some(Icon::X));
                            }
                        } else {
                            if button_c(
                                ui,
                                Some(Icon::Check),
                                s.t("just_short"),
                                BKind::Ghost,
                                Some(OK),
                                None,
                            )
                            .clicked()
                            {
                                v.acts.push(Act::Quick {
                                    m: code.clone(),
                                    just: true,
                                    slot: i as i32,
                                });
                            }
                            if button_c(
                                ui,
                                Some(Icon::X),
                                s.t("absence_btn"),
                                BKind::Ghost,
                                Some(BA),
                                None,
                            )
                            .clicked()
                            {
                                v.acts.push(Act::Quick {
                                    m: code.clone(),
                                    just: false,
                                    slot: i as i32,
                                });
                            }
                        }
                    });
                }
            });
        }
    }

    // --- Semana
    section_title(ui, false, Some(Icon::Grid), s.t("week"), |_| {});
    let days = i18n::days(lang);
    let tbl = Table::new(
        ui,
        &[
            W::Px(112.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
        ],
        680.0,
    );
    let o = RowOpts {
        pad_t: 4.0,
        pad_b: 8.0,
        hover_bg: false,
        top_align: true,
        ..Default::default()
    };
    table_row(ui, &tbl, &o, "wk-h", |ui, c| {
        if c == 0 {
            mu_text(ui, s.t("ph_time"), 11.5);
        } else {
            let d = c as u32;
            let today_col = d == dow;
            let num = week_date(d).format("%d").to_string();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let col = if today_col {
                    Color32::from_rgb(0x93, 0xc5, 0xfd)
                } else {
                    MU
                };
                let w = {
                    let g1 = ui.painter().layout_no_wrap(
                        days[c].to_string(),
                        FontId::new(11.5, egui::FontFamily::Proportional),
                        col,
                    );
                    let g2 = ui.painter().layout_no_wrap(
                        num.clone(),
                        FontId::new(10.0, egui::FontFamily::Proportional),
                        col,
                    );
                    g1.size().x + g2.size().x + 4.0
                };
                ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                ui.add(
                    egui::Label::new(if today_col {
                        btxt(days[c], 11.5, col)
                    } else {
                        txt(days[c], 11.5, col)
                    })
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .selectable(false),
                );
                ui.add(
                    egui::Label::new(txt(&num, 10.0, alpha(col, 0.65)))
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .selectable(false),
                );
            });
        }
    });
    let week_dates: Vec<String> = (0..=5u32)
        .map(|d| {
            if d == 0 {
                String::new()
            } else {
                week_date(d).format("%Y-%m-%d").to_string()
            }
        })
        .collect();
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, sl) in s.slots.iter().enumerate() {
        let mut bgs: Vec<Option<Color32>> = vec![None];
        for d in 1..=5u32 {
            let code = s
                .sched
                .get(&d)
                .and_then(|r| r.get(i))
                .cloned()
                .unwrap_or_default();
            if code.is_empty() || d != dow {
                bgs.push(None);
                continue;
            }
            let mc = hex_to_color(&s.mod_color(&code));
            bgs.push(match state_at(sl) {
                0 => Some(alpha(OK, 0.11)),
                1 => Some(alpha(mc, 0.16)),
                _ => None,
            });
        }
        let o = RowOpts {
            border: false,
            hover_bg: false,
            top_align: true,
            bg: RowBg::Cells(bgs),
            pad_t: 10.0,
            pad_b: 10.0,
            ..Default::default()
        };
        table_row(ui, &tbl, &o, ("wk", i), |ui, c| {
            if c == 0 {
                mu_text(ui, &format!("{} – {}", sl.start, sl.end), 12.0);
                return;
            }
            let d = c as u32;
            let code = s
                .sched
                .get(&d)
                .and_then(|r| r.get(i))
                .cloned()
                .unwrap_or_default();
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                if code.is_empty() {
                    ui.add(egui::Label::new(txt("—", 14.0, white(25))).selectable(false));
                    return;
                }
                let st = if d == dow { state_at(sl) } else { 9 };
                let col = s.mod_color(&code);
                let resp = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let w = {
                            let g = ui.painter().layout_no_wrap(
                                code.clone(),
                                FontId::new(13.0, bold_family()),
                                TX,
                            );
                            15.0 + g.size().x + if st == 0 { 6.0 + 16.0 } else { 0.0 }
                        };
                        ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                        if st == 0 {
                            ui.scope(|ui| {
                                ui.set_opacity(0.75);
                                badge(ui, &code, &col, 13.0);
                            });
                            icon_widget(ui, Icon::Check, 16.0, OK);
                        } else {
                            badge(ui, &code, &col, 13.0);
                        }
                    })
                    .response;
                match st {
                    0 => tip(ui, &resp, s.t("st_done"), OK),
                    1 => tip(ui, &resp, s.t("st_now"), hex_to_color(&col)),
                    _ => {}
                }
                let cell_tasks = tasks_for_module_on_date(s, &code, &week_dates[c]);
                if !cell_tasks.is_empty() {
                    ui.add_space(8.0);
                    ui.spacing_mut().item_spacing.y = 5.0;
                    for tk in cell_tasks {
                        let t = format!("{} {}", if tk.is_exam() { "📝" } else { "•" }, tk.title);
                        let r = mini_task(ui, &t, hex_to_color(&col), tk.is_exam());
                        let time: String = tk.due.chars().skip(11).take(5).collect();
                        tip(ui, &r, &format!("{} ({})", tk.title, time), TX);
                        if r.clicked() {
                            v.acts.push(Act::GoTask(tk.id.clone()));
                        }
                    }
                }
            });
        });
    }
}

// ---------------------------------------------------------------------------
// TAREAS
// ---------------------------------------------------------------------------

pub fn tasks_page(ui: &mut Ui, s: &State, v: &mut View) {
    let lang = s.lang();

    // creador
    {
        let mod_o = mod_opts(s, true);
        let kind_o = vec![
            DdOpt::new("tarea", s.t("task")),
            DdOpt::new("examen", s.t("exam")),
        ];
        let note_o = note_options(s);
        let total = ui.available_width();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            let rest = 140.0 + 110.0 + 160.0 + 190.0 + 100.0 + 10.0 * 5.0;
            let title_w = (total - rest).max(160.0);
            text_input(ui, &mut v.kt, s.t("title_ph"), title_w);
            dropdown(
                ui,
                "km",
                &mut v.km,
                &mod_o,
                DdStyle {
                    width: Some(140.0),
                    ..Default::default()
                },
            );
            dropdown(
                ui,
                "kk",
                &mut v.kk,
                &kind_o,
                DdStyle {
                    width: Some(110.0),
                    ..Default::default()
                },
            );
            dropdown(
                ui,
                "kn",
                &mut v.kn,
                &note_o,
                DdStyle {
                    width: Some(160.0),
                    ..Default::default()
                },
            );
            picker(
                ui,
                "kd",
                &mut v.kd,
                PickKind::DateTime,
                lang,
                PickStyle {
                    width: Some(190.0),
                    cell: false,
                },
            );
            if button(ui, Some(Icon::Plus), s.t("add"), BKind::Primary).clicked() {
                v.acts.push(Act::AddTask);
            }
        });
        ui.add_space(22.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::ZERO, border());
        ui.add_space(26.0);
    }

    if s.tasks.is_empty() {
        ui.add_space(48.0);
        ui.vertical_centered(|ui| mu_text(ui, s.t("no_pending_tasks"), 14.0));
        return;
    }

    let mut sorted: Vec<&Task> = s.tasks.iter().collect();
    sorted.sort_by(|a, b| a.done.cmp(&b.done).then(a.due.cmp(&b.due)));
    let now = now_ms();
    let tbl = Table::new(
        ui,
        &[
            W::Px(54.0),
            W::Flex(1.0),
            W::Px(110.0),
            W::Px(36.0),
            W::Px(36.0),
        ],
        0.0,
    );
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, tk) in sorted.iter().enumerate() {
        let l = due_ms(&tk.due).map(|d| d - now).unwrap_or(0);
        let badge_c = if tk.done {
            OK
        } else if l < 0 {
            BA
        } else if l < 86_400_000 {
            WA
        } else {
            OK
        };
        let linked = s
            .notes
            .iter()
            .find(|nn| nn.id == tk.note_id || nn.task_id == tk.id);
        let hl = v.highlighted(&tk.id);
        let o = RowOpts {
            border: false,
            pad_t: 10.0,
            pad_b: 10.0,
            pad_x: 10.0,
            driver: Some(1),
            bg: if hl {
                RowBg::Fill(alpha(JU, 0.14))
            } else {
                RowBg::None
            },
            left_bar: if hl { Some(JU) } else { None },
            opacity: if tk.done { Some(0.35) } else { None },
            ..Default::default()
        };
        let rect = table_row(ui, &tbl, &o, ("task", i), |ui, c| match c {
            0 => {
                let mut d = tk.done;
                ui.add_space(8.0);
                if checkbox(ui, &mut d, true).changed() {
                    v.acts.push(Act::ToggleTask(tk.id.clone()));
                }
            }
            1 => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if tk.is_exam() {
                            ui.add(
                                egui::Label::new(btxt(
                                    s.t("exam").to_uppercase(),
                                    10.5,
                                    Color32::from_rgb(0xf8, 0x71, 0x71),
                                ))
                                .selectable(false),
                            );
                        }
                        label_trunc(ui, btxt(&tk.title, 15.0, TX));
                    });
                    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if !tk.m.is_empty() {
                            badge(ui, &tk.m, &s.mod_color(&tk.m), 11.0);
                        }
                        mu_text(ui, &tk.due.replace('T', " "), 12.0);
                        match linked {
                            Some(nn) => {
                                let t: String = if !nn.title.is_empty() {
                                    nn.title.clone()
                                } else if !nn.text.is_empty() {
                                    nn.text.chars().take(24).collect()
                                } else {
                                    "Ver nota".into()
                                };
                                let fg = Color32::from_rgb(0xfd, 0xe6, 0x8a);
                                let r = small_btn(
                                    ui,
                                    &format!("📝 {}", t),
                                    fg,
                                    alpha(fg, 0.14),
                                    alpha(fg, 0.24),
                                    11.5,
                                );
                                tip(ui, &r, "Abrir nota vinculada", MU);
                                if r.clicked() {
                                    v.acts.push(Act::GoNote(nn.id.clone()));
                                }
                            }
                            None => {
                                let r =
                                    small_btn(ui, "+ Nota", MU, Color32::TRANSPARENT, fill(), 11.5);
                                tip(ui, &r, "Crear nota para esta tarea", MU);
                                if r.clicked() {
                                    v.acts.push(Act::NoteForTask(tk.id.clone()));
                                }
                            }
                        }
                    });
                });
            }
            2 => {
                let txt_s = if tk.done {
                    s.t("done_pill").to_string()
                } else {
                    left(lang, l)
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, &txt_s, badge_c, 12.5, None);
                });
            }
            3 => {
                let r = icon_btn(ui, Icon::Edit, true);
                tip(ui, &r, s.t("edit"), MU);
                if r.clicked() {
                    v.acts.push(Act::EditTask(tk.id.clone()));
                }
            }
            _ => {
                let r = icon_btn(ui, Icon::Trash, false);
                tip(ui, &r, s.t("del_tip"), MU);
                if r.clicked() {
                    v.acts.push(Act::DelTask(tk.id.clone()));
                }
            }
        });
        if v.scroll_to.as_deref() == Some(tk.id.as_str()) {
            ui.scroll_to_rect(rect, Some(Align::Center));
            v.scroll_to = None;
        }
    }
}

// ---------------------------------------------------------------------------
// AJUSTES
// ---------------------------------------------------------------------------

fn labeled<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        mu_text(ui, text, 14.0);
        add(ui)
    })
    .inner
}

fn rule(ui: &mut Ui, below: f32, above: f32) {
    ui.add_space(above);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::ZERO, border());
    ui.add_space(below);
}

pub fn settings_page(ui: &mut Ui, s: &State, v: &mut View) {
    let lang = s.lang();
    let num = |x: f64| fmt_num(x);

    // --- Actualizaciones
    section_title(ui, false, None, s.t("update_title"), |_| {});
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.add(
            egui::Label::new(txt(
                format!("{} v{}", s.t("update_current"), updater::CURRENT_VERSION),
                14.0,
                MU,
            ))
            .selectable(false),
        );
        if button(ui, None, s.t("update_check_btn"), BKind::Normal).clicked() {
            v.acts.push(Act::CheckUpdates);
        }
    });

    match updater::status() {
        UpdateStatus::Idle => {}
        UpdateStatus::Checking => {
            ui.add_space(6.0);
            mu_text(ui, s.t("update_checking"), 13.0);
        }
        UpdateStatus::UpToDate => {
            ui.add_space(6.0);
            mu_text(ui, s.t("update_uptodate"), 13.0);
        }
        UpdateStatus::Available { version } => {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.add(
                    egui::Label::new(btxt(
                        format!("{} v{}", s.t("update_available"), version),
                        13.5,
                        OK,
                    ))
                    .selectable(false),
                );
                if button(ui, Some(Icon::Plus), s.t("update_download_btn"), BKind::Primary).clicked() {
                    v.acts.push(Act::InstallUpdate(version));
                }
            });
        }
        UpdateStatus::Downloading { .. } => {
            ui.add_space(6.0);
            mu_text(ui, s.t("update_downloading"), 13.0);
        }
        UpdateStatus::Installed { version } => {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.add(
                    egui::Label::new(btxt(
                        format!("{} (v{})", s.t("update_installed"), version),
                        13.5,
                        OK,
                    ))
                    .selectable(false),
                );
                if button(ui, None, s.t("update_restart_btn"), BKind::Primary).clicked() {
                    v.acts.push(Act::RestartApp);
                }
            });
        }
        UpdateStatus::Error(msg) => {
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(txt(
                    format!("{} {}", s.t("update_error"), msg),
                    13.0,
                    BA,
                ))
                .wrap()
                .selectable(false),
            );
        }
    }
    rule(ui, 16.0, 14.0);

    // --- Aplicación
    section_title(ui, true, None, s.t("app_title"), |_| {});
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let mut code = s.lang.clone();
        let opts = vec![
            DdOpt::new("es", "Español (España)"),
            DdOpt::new("en", "English"),
            DdOpt::new("ca", "Català"),
        ];
        labeled(ui, s.t("lang_lbl"), |ui| {
            if dropdown(
                ui,
                "cfg-lang",
                &mut code,
                &opts,
                DdStyle {
                    width: Some(190.0),
                    ..Default::default()
                },
            ) {
                v.acts.push(Act::ChangeLang(code.clone()));
            }
        });
        ui.add_space(12.0);
        labeled(ui, s.t("entity_lbl"), |ui| {
            if let Some(x) = text_commit(
                ui,
                Id::unique("cfg-entity"),
                &s.entity_name(),
                130.0,
                s.t("default_entity"),
                false,
                false,
                None,
            ) {
                v.acts.push(Act::Cfg(CfgField::Entity, x));
            }
        });
    });
    rule(ui, 16.0, 14.0);

    // --- Perfil
    section_title(ui, true, None, s.t("profile_title"), |ui| {
        if button(ui, None, s.t("export_preset"), BKind::Normal).clicked() {
            v.acts.push(Act::ExportPreset);
        }
        if button(ui, None, s.t("import_preset"), BKind::Normal).clicked() {
            v.acts.push(Act::ImportPreset);
        }
    });
    let total = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let w = (total - 20.0) / 3.0;
        if let Some(x) = text_commit(
            ui,
            Id::unique("cfg-center"),
            &s.profile.center,
            w,
            s.t("center_ph"),
            false,
            false,
            None,
        ) {
            v.acts.push(Act::Cfg(CfgField::Center, x));
        }
        if let Some(x) = text_commit(
            ui,
            Id::unique("cfg-course"),
            &s.profile.course,
            w,
            s.t("course_ph"),
            false,
            false,
            None,
        ) {
            v.acts.push(Act::Cfg(CfgField::Course, x));
        }
        if let Some(x) = text_commit(
            ui,
            Id::unique("cfg-student"),
            &s.profile.student,
            w,
            s.t("student_ph"),
            false,
            false,
            None,
        ) {
            v.acts.push(Act::Cfg(CfgField::Student, x));
        }
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 22.0;
        labeled(ui, s.t("weeks_lbl"), |ui| {
            if let Some(x) = number_cell(
                ui,
                Id::unique("cfg-weeks"),
                &num(s.weeks),
                NumOpts {
                    min: 1.0,
                    max: 52.0,
                    step: 1.0,
                    width: 84.0,
                    compact: false,
                    hint: "",
                },
            ) {
                v.acts.push(Act::Cfg(CfgField::Weeks, x));
            }
        });
        labeled(ui, s.t("limit_lbl"), |ui| {
            if let Some(x) = number_cell(
                ui,
                Id::unique("cfg-lim"),
                &num(s.limit),
                NumOpts {
                    min: 1.0,
                    max: 100.0,
                    step: 1.0,
                    width: 84.0,
                    compact: false,
                    hint: "",
                },
            ) {
                v.acts.push(Act::Cfg(CfgField::Limit, x));
            }
        });
        let r = labeled(ui, s.t("class_min_lbl"), |ui| {
            number_cell(
                ui,
                Id::unique("cfg-dur"),
                &num(s.slot_dur),
                NumOpts {
                    min: 10.0,
                    max: 240.0,
                    step: 5.0,
                    width: 88.0,
                    compact: false,
                    hint: "",
                },
            )
        });
        if let Some(x) = r {
            v.acts.push(Act::Cfg(CfgField::SlotDur, x));
        }
    });

    // --- Módulos
    section_title(ui, false, None, &s.entity_name(), |_| {});
    {
        let total = ui.available_width();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            color_swatch(ui, "nm-color", &mut v.nm_color, lang, false);
            text_input(ui, &mut v.nm_code, s.t("code_ph"), 140.0);
            let name_w = (total - 36.0 - 140.0 - 82.0 - 105.0 - 130.0 - 10.0 * 6.0).max(120.0);
            text_input(ui, &mut v.nm_name, s.t("mod_name_ph"), name_w);
            number_box(
                ui,
                Id::unique("nm-wk"),
                &mut v.nm_wk,
                NumOpts {
                    min: 0.0,
                    max: 40.0,
                    step: 1.0,
                    width: 92.0,
                    compact: false,
                    hint: "c/sem",
                },
            );
            number_box(
                ui,
                Id::unique("nm-tot"),
                &mut v.nm_tot,
                NumOpts {
                    min: 0.0,
                    max: 1000.0,
                    step: 0.5,
                    width: 105.0,
                    compact: false,
                    hint: "h total",
                },
            );
            let lbl = format!("{} {}", s.t("add"), s.entity_singular().to_lowercase());
            if button(ui, None, &lbl, BKind::Primary).clicked() {
                v.acts.push(Act::AddMod);
            }
        });
    }
    rule(ui, 12.0, 14.0);

    let tbl = Table::new(
        ui,
        &[
            W::Px(56.0),
            W::Px(85.0),
            W::Flex(1.0),
            W::Px(110.0),
            W::Px(80.0),
            W::Px(120.0),
            W::Px(90.0),
            W::Px(46.0),
        ],
        0.0,
    );
    table_header(
        ui,
        &tbl,
        &[
            (s.t("th_color"), Align::Min),
            (s.t("th_code"), Align::Min),
            (s.t("th_name"), Align::Min),
            (s.t("th_cwk"), Align::Min),
            (s.t("th_hwk"), Align::Min),
            (s.t("th_tot_fix"), Align::Min),
            (s.t("th_calc"), Align::Min),
            ("", Align::Min),
        ],
        4.0,
    );
    ui.spacing_mut().item_spacing.y = 0.0;
    for (idx, m) in s.mods.iter().enumerate() {
        let o = RowOpts {
            border: false,
            pad_t: 6.0,
            pad_b: 6.0,
            driver: Some(2),
            ..Default::default()
        };
        table_row(ui, &tbl, &o, ("mod", idx), |ui, c| match c {
            0 => {
                let mut col = m.color.clone();
                if color_swatch(ui, ("mcol", idx), &mut col, lang, true) {
                    v.acts.push(Act::EditMod {
                        idx,
                        field: ModField::Color,
                        val: col,
                    });
                }
            }
            1 => {
                badge(ui, &m.code, &m.color, 14.0);
            }
            2 => {
                let w = ui.available_width();
                if let Some(x) = text_commit(
                    ui,
                    Id::unique(("mod-name", &m.code)),
                    &m.name,
                    w,
                    "",
                    true,
                    false,
                    None,
                ) {
                    v.acts.push(Act::EditMod {
                        idx,
                        field: ModField::Name,
                        val: x,
                    });
                }
            }
            3 => {
                let w = ui.available_width().min(90.0);
                if let Some(x) = number_cell(
                    ui,
                    Id::unique(("mod-cwk", &m.code)),
                    &num(m.c_wk),
                    NumOpts {
                        min: 0.0,
                        max: 40.0,
                        step: 1.0,
                        width: w,
                        compact: true,
                        hint: "",
                    },
                ) {
                    v.acts.push(Act::EditMod {
                        idx,
                        field: ModField::CWk,
                        val: x,
                    });
                }
            }
            4 => mu_text(ui, &format!("{}h", fmt_h(s.mod_weekly_hours(m))), 14.0),
            5 => {
                let w = ui.available_width().min(110.0);
                let cur = m.total.map(num).unwrap_or_default();
                if let Some(x) = number_cell(
                    ui,
                    Id::unique(("mod-tot", &m.code)),
                    &cur,
                    NumOpts {
                        min: 0.5,
                        max: 1000.0,
                        step: 0.5,
                        width: w,
                        compact: true,
                        hint: s.t("auto").to_string().leak(),
                    },
                ) {
                    v.acts.push(Act::EditMod {
                        idx,
                        field: ModField::Total,
                        val: x,
                    });
                }
            }
            6 => {
                label(ui, btxt(format!("{}h", fmt_h(s.mod_hours(m))), 14.0, MU));
            }
            _ => {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_btn(ui, Icon::Trash, false).clicked() {
                        v.acts.push(Act::DelMod(m.code.clone()));
                    }
                });
            }
        });
    }

    // --- Horario
    section_title(ui, false, None, s.t("edit_sched_title"), |ui| {
        if button(ui, None, s.t("clear_sched"), BKind::Danger).clicked() {
            v.acts.push(Act::ClearSched);
        }
        if button(ui, None, s.t("add_slot"), BKind::Normal).clicked() {
            v.acts.push(Act::AddSlot);
        }
        picker(
            ui,
            "ns-end",
            &mut v.ns_end,
            PickKind::Time,
            lang,
            PickStyle {
                width: Some(104.0),
                cell: false,
            },
        );
        mu_text(ui, "→", 14.0);
        picker(
            ui,
            "ns-start",
            &mut v.ns_start,
            PickKind::Time,
            lang,
            PickStyle {
                width: Some(104.0),
                cell: false,
            },
        );
    });

    let days = i18n::days(lang);
    let tbl = Table::new(
        ui,
        &[
            W::Px(110.0),
            W::Px(110.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Flex(1.0),
            W::Px(50.0),
        ],
        680.0,
    );
    let o = RowOpts {
        pad_t: 4.0,
        pad_b: 8.0,
        hover_bg: false,
        top_align: true,
        ..Default::default()
    };
    table_row(ui, &tbl, &o, "sch-h", |ui, c| {
        let l = match c {
            0 => s.t("th_start_time"),
            1 => s.t("th_end_time"),
            2..=6 => days[c - 1],
            _ => "",
        };
        if (2..=6).contains(&c) {
            ui.with_layout(Layout::top_down(Align::Center), |ui| mu_text(ui, l, 11.5));
        } else {
            mu_text(ui, l, 11.5);
        }
    });
    let mut code_opts = vec![DdOpt::new("", "—")];
    for m in &s.mods {
        code_opts.push(DdOpt::with_dot(
            m.code.clone(),
            m.code.clone(),
            hex_to_color(&m.color),
        ));
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, sl) in s.slots.iter().enumerate() {
        let o = RowOpts {
            border: false,
            pad_t: 6.0,
            pad_b: 6.0,
            driver: Some(2),
            ..Default::default()
        };
        table_row(ui, &tbl, &o, ("slot", i), |ui, c| match c {
            0 | 1 => {
                let end = c == 1;
                let mut val = if end {
                    sl.end.clone()
                } else {
                    sl.start.clone()
                };
                let w = ui.available_width();
                if picker(
                    ui,
                    ("slot-t", i, c),
                    &mut val,
                    PickKind::Time,
                    lang,
                    PickStyle {
                        width: Some(w),
                        cell: true,
                    },
                ) {
                    v.acts.push(Act::EditSlot { idx: i, end, val });
                }
            }
            2..=6 => {
                let d = (c - 1) as u32;
                let mut cur = s
                    .sched
                    .get(&d)
                    .and_then(|r| r.get(i))
                    .cloned()
                    .unwrap_or_default();
                let w = ui.available_width();
                if dropdown(
                    ui,
                    ("cell", d, i),
                    &mut cur,
                    &code_opts,
                    DdStyle {
                        width: Some(w),
                        cell: true,
                        ..Default::default()
                    },
                ) {
                    v.acts.push(Act::SetCell {
                        day: d,
                        idx: i,
                        code: cur,
                    });
                }
            }
            _ => {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let r = icon_btn(ui, Icon::Trash, false);
                    tip(ui, &r, s.t("rem_slot"), MU);
                    if r.clicked() {
                        v.acts.push(Act::DelSlot(i));
                    }
                });
            }
        });
    }
    let _ = (Datelike::year(&Local::now()),);
}