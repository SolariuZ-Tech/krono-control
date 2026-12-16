//! Calendario de faltas (sólo los meses con faltas, agrupados por año).
//! Pasar el ratón por un día muestra su resumen; un clic lo deja fijo para editar o borrar.

use crate::app::*;
use crate::i18n::{self, Lang};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use chrono::{Datelike, Local, NaiveDate};
use egui::{
    pos2, vec2, Align, Align2, CornerRadius, FontId, Id, Layout, Rect, Sense, Stroke, StrokeKind,
    Ui,
};
use std::collections::BTreeMap;

const GAP: f32 = 14.0;
const MIN_W: f32 = 205.0;
const PAD: f32 = 10.0;
const HEAD_H: f32 = 56.0; // nombre del mes + iniciales de los días
const ROW_H: f32 = 29.0;

// ---------------------------------------------------------------------------
// Lógica de fechas
// ---------------------------------------------------------------------------

/// Meses con faltas agrupados por año natural, todo en orden cronológico
pub fn months_by_year(dates: &[NaiveDate]) -> BTreeMap<i32, Vec<u32>> {
    let mut years: BTreeMap<i32, Vec<u32>> = BTreeMap::new();
    for d in dates {
        years.entry(d.year()).or_default().push(d.month());
    }
    for months in years.values_mut() {
        months.sort_unstable();
        months.dedup();
    }
    years
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}

fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Resumen de un día
// ---------------------------------------------------------------------------

fn day_title(lang: Lang, date: NaiveDate, list: &[&Absence]) -> String {
    let total: f64 = list.iter().map(|x| x.h).sum();
    format!(
        "{} · {}h",
        i18n::fmt_locale_date(lang, date.year(), date.month(), date.day()),
        fmt_h(total)
    )
}

/// Texto del tooltip
fn day_summary(s: &State, date: NaiveDate, list: &[&Absence]) -> String {
    let mut out = day_title(s.lang(), date, list);
    for x in list {
        let kind = if x.just {
            s.t("just_short")
        } else {
            s.t("unjust_short")
        };
        out.push_str(&format!("\n{} · {}h · {}", x.m, fmt_h(x.h), kind));
        if !x.note.is_empty() {
            let mut note: String = x.note.chars().take(32).collect();
            if x.note.chars().count() > 32 {
                note.push('…');
            }
            out.push_str(&format!(" · {}", note.replace('\n', " ")));
        }
    }
    out
}

/// Contenido del popup fijado con un clic
fn day_detail(
    ui: &mut Ui,
    s: &State,
    acts: &mut Vec<Act>,
    date: NaiveDate,
    list: &[&Absence],
    close: &mut bool,
) {
    label(ui, btxt(day_title(s.lang(), date, list), 14.0, TX));
    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .max_height(300.0)
        .min_scrolled_height(300.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for x in list {
                let (line, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, border());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    badge(ui, &x.m, &s.mod_color(&x.m), 14.0);
                    label(ui, btxt(format!("{}h", fmt_h(x.h)), 14.0, TX));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let r = icon_btn(ui, Icon::Trash, false);
                        tip(ui, &r, s.t("del_tip"), MU);
                        if r.clicked() {
                            acts.push(Act::DelAbs(x.id.clone()));
                            *close = list.len() == 1;
                        }
                        let r = icon_btn(ui, Icon::Edit, true);
                        tip(ui, &r, s.t("edit"), MU);
                        if r.clicked() {
                            acts.push(Act::EditAbs(x.id.clone()));
                            *close = true;
                        }
                    });
                });
                if x.just {
                    pill(ui, s.t("just_short"), JU, 12.5, Some(Icon::Check));
                } else {
                    pill(ui, s.t("unjust_short"), OK, 12.5, Some(Icon::X));
                }
                if !x.note.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(txt(&x.note, 13.0, MU))
                            .wrap()
                            .selectable(false),
                    );
                }
                ui.add_space(8.0);
            }
        });
}

// ---------------------------------------------------------------------------
// Dibujo
// ---------------------------------------------------------------------------

/// Cabecera de cada año: número y línea hasta el borde
fn year_header(ui: &mut Ui, year: i32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        label(ui, btxt(year.to_string(), 15.0, TX));
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::ZERO, border());
    });
}

/// `list`: faltas ya filtradas por materia y por justificadas/injustificadas
pub fn abs_calendar(ui: &mut Ui, s: &State, v: &mut View, list: &[&Absence]) {
    let today = Local::now().date_naive();

    let mut days: BTreeMap<NaiveDate, Vec<&Absence>> = BTreeMap::new();
    for x in list {
        if let Some(d) = parse_date(&x.date) {
            days.entry(d).or_default().push(x);
        }
    }

    if days.is_empty() {
        ui.add_space(14.0);
        label(ui, txt(s.t("no_records"), 14.0, MU));
        return;
    }

    let total_w = ui.available_width();
    let cols = (((total_w + GAP) / (MIN_W + GAP)).floor() as usize).clamp(1, 4);
    let w = (total_w - GAP * (cols as f32 - 1.0)) / cols as f32;
    let h = HEAD_H + 6.0 * ROW_H + PAD;

    let dates: Vec<NaiveDate> = days.keys().copied().collect();
    for (i, (year, months)) in months_by_year(&dates).iter().enumerate() {
        if i > 0 {
            ui.add_space(18.0);
        }
        year_header(ui, *year);
        ui.add_space(8.0);

        let rows = months.len().div_ceil(cols);
        let (area, _) =
            ui.allocate_exact_size(vec2(total_w, rows as f32 * (h + GAP) - GAP), Sense::hover());
        for (i, month) in months.iter().enumerate() {
            let min = area.min + vec2((i % cols) as f32 * (w + GAP), (i / cols) as f32 * (h + GAP));
            month_card(
                ui,
                s,
                v,
                &days,
                Rect::from_min_size(min, vec2(w, h)),
                *year,
                *month,
                today,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn month_card(
    ui: &mut Ui,
    s: &State,
    v: &mut View,
    days: &BTreeMap<NaiveDate, Vec<&Absence>>,
    card: Rect,
    year: i32,
    month: u32,
    today: NaiveDate,
) {
    let lang = s.lang();
    ui.painter().rect_filled(card, CornerRadius::same(14), CARD);
    ui.painter().rect_stroke(
        card,
        CornerRadius::same(14),
        Stroke::new(1.0, border()),
        StrokeKind::Inside,
    );

    // el año ya sale en la cabecera del grupo
    let name = capitalized(i18n::months(lang)[month as usize - 1]);
    ui.painter().text(
        pos2(card.left() + PAD + 4.0, card.top() + 18.0),
        Align2::LEFT_CENTER,
        name,
        FontId::new(13.5, bold_family()),
        TX,
    );
    let month_h: f64 = days
        .iter()
        .filter(|(d, _)| d.year() == year && d.month() == month)
        .flat_map(|(_, l)| l)
        .map(|x| x.h)
        .sum();
    if month_h > 0.0 {
        ui.painter().text(
            pos2(card.right() - PAD - 4.0, card.top() + 18.0),
            Align2::RIGHT_CENTER,
            format!("{}h", fmt_h(month_h)),
            FontId::new(12.0, bold_family()),
            MU,
        );
    }

    let cw = (card.width() - 2.0 * PAD) / 7.0;
    let left = card.left() + PAD;
    let small = FontId::new(10.0, egui::FontFamily::Proportional);
    for (c, d) in i18n::dow(lang).iter().enumerate() {
        ui.painter().text(
            pos2(left + (c as f32 + 0.5) * cw, card.top() + 42.0),
            Align2::CENTER_CENTER,
            d,
            small.clone(),
            PLACEHOLDER,
        );
    }

    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return;
    };
    let offset = first.weekday().num_days_from_monday();
    for day in 1..=days_in_month(year, month) {
        let Some(date) = NaiveDate::from_ymd_opt(year, month, day) else {
            continue;
        };
        let n = offset + day - 1;
        let col = n % 7;
        let cell = Rect::from_min_size(
            pos2(
                left + col as f32 * cw,
                card.top() + HEAD_H + (n / 7) as f32 * ROW_H,
            ),
            vec2(cw, ROW_H),
        );
        let mark = Rect::from_center_size(cell.center(), vec2((cw - 4.0).min(32.0), ROW_H - 4.0));
        let list = days.get(&date);

        if let Some(list) = list {
            day_cell(ui, s, v, date, list, cell, mark);
        }
        if date == today {
            ui.painter().rect_stroke(
                mark,
                CornerRadius::same(7),
                Stroke::new(1.5, BLUE_FOCUS),
                StrokeKind::Inside,
            );
        }
        let (font, color) = match list {
            Some(_) => (FontId::new(12.5, bold_family()), TX),
            None => (
                FontId::new(12.0, egui::FontFamily::Proportional),
                if col >= 5 { PLACEHOLDER } else { MU },
            ),
        };
        ui.painter()
            .text(cell.center(), Align2::CENTER_CENTER, day, font, color);
    }
}

/// Día con faltas: color, tooltip y popup con el detalle
fn day_cell(
    ui: &mut Ui,
    s: &State,
    v: &mut View,
    date: NaiveDate,
    list: &[&Absence],
    cell: Rect,
    mark: Rect,
) {
    let id = Id::unique(("cal-day", date.num_days_from_ce()));
    let ctx = ui.ctx().clone();
    let resp = ui.interact(cell, id, Sense::click());
    let open = popup_is_open(&ctx, id);

    let a = if resp.hovered() || open { 0.55 } else { 0.34 };
    let unjust = list.iter().any(|x| !x.just);
    let just = list.iter().any(|x| x.just);
    let main = if unjust { OK } else { JU };
    ui.painter()
        .rect_filled(mark, CornerRadius::same(7), alpha(main, a));
    if unjust && just {
        // día mixto: mitad verde (injust.), mitad azul (justif.)
        let half = Rect::from_min_max(pos2(mark.center().x, mark.top()), mark.max);
        ui.painter().rect_filled(
            half,
            CornerRadius {
                nw: 0,
                sw: 0,
                ne: 7,
                se: 7,
            },
            CARD,
        );
        ui.painter().rect_filled(
            half,
            CornerRadius {
                nw: 0,
                sw: 0,
                ne: 7,
                se: 7,
            },
            alpha(JU, a),
        );
    }
    if open {
        ui.painter().rect_stroke(
            mark,
            CornerRadius::same(7),
            focus_ring(),
            StrokeKind::Outside,
        );
    }

    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        if popup_owner(&ctx).is_none() {
            show_tip(&ctx, &day_summary(s, date, list), main);
        }
    }
    if resp.clicked() {
        popup_set(&ctx, if open { None } else { Some(id) });
    }
    if popup_is_open(&ctx, id) {
        let out = show_popup(&ctx, id, cell, Some(290.0), 12, |ui, close| {
            day_detail(ui, s, &mut v.acts, date, list, close);
        });
        if out.escape || out.outside {
            popup_set(&ctx, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn months_grouped_by_year() {
        let dates = [
            d(2027, 1, 8),
            d(2026, 9, 15),
            d(2026, 9, 22),
            d(2026, 12, 1),
        ];
        let years: Vec<_> = months_by_year(&dates).into_iter().collect();
        assert_eq!(years, vec![(2026, vec![9, 12]), (2027, vec![1])]);
    }

    #[test]
    fn february_length() {
        assert_eq!(days_in_month(2027, 2), 28);
        assert_eq!(days_in_month(2028, 2), 29);
        assert_eq!(days_in_month(2026, 12), 31);
    }
}
