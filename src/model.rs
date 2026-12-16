//! Modelo de datos, cálculos y migración (equivalente a state.js / core.js).
//! El formato JSON es 100 % compatible con el de la versión Tauri/JS.

use crate::i18n::{self, Lang};
use chrono::{Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const DEFAULT_COLOR: &str = "#71717a";
pub const SCHEMA_VERSION: u32 = 6;

/// Colores de los post-its: (clave, fondo, texto)
pub const NOTE_COLORS: &[(&str, [u8; 3], [u8; 3])] = &[
    ("amarillo", [0xfd, 0xe6, 0x8a], [0x42, 0x20, 0x06]),
    ("rosa", [0xfb, 0xcf, 0xe8], [0x50, 0x07, 0x24]),
    ("verde", [0xbb, 0xf7, 0xd0], [0x05, 0x2e, 0x16]),
    ("azul", [0xbf, 0xdb, 0xfe], [0x17, 0x25, 0x54]),
    ("naranja", [0xfe, 0xd7, 0xaa], [0x43, 0x14, 0x07]),
    ("lila", [0xe9, 0xd5, 0xff], [0x3b, 0x07, 0x64]),
];

pub fn note_color(key: &str) -> ([u8; 3], [u8; 3]) {
    NOTE_COLORS
        .iter()
        .find(|c| c.0 == key)
        .map(|c| (c.1, c.2))
        .unwrap_or((NOTE_COLORS[0].1, NOTE_COLORS[0].2))
}

pub fn is_note_color(key: &str) -> bool {
    NOTE_COLORS.iter().any(|c| c.0 == key)
}

// ---------------------------------------------------------------------------
// Utilidades numéricas / de tiempo
// ---------------------------------------------------------------------------

pub fn round2(n: f64) -> f64 {
    ((n + f64::EPSILON) * 100.0).round() / 100.0
}

/// fmtH de core.js
pub fn fmt_h(n: f64) -> String {
    let v = round2(n);
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        let s = format!("{:.2}", v);
        let s = s.trim_end_matches('0');
        s.trim_end_matches('.').to_string()
    }
}

pub fn mins(s: &str) -> i32 {
    let s = if s.is_empty() { "00:00" } else { s };
    let mut it = s.split(':');
    let h: i32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    let m: i32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    h * 60 + m
}

pub fn hhmm(m: i32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn pad_ymd(y: i32, m0: i32, d: i32) -> String {
    format!("{:04}-{:02}-{:02}", y, m0 + 1, d)
}

pub fn uid() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn parse_local_dt(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S"))
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f"))
        .or_else(|_| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.and_hms_opt(0, 0, 0).unwrap())
        })
        .ok()
}

/// Milisegundos (epoch) de una fecha-hora local "YYYY-MM-DDTHH:MM"
pub fn due_ms(s: &str) -> Option<i64> {
    let n = parse_local_dt(s)?;
    Local
        .from_local_datetime(&n)
        .earliest()
        .map(|d| d.timestamp_millis())
}

pub fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

// ---------------------------------------------------------------------------
// Serde helpers (tolerantes, como JS)
// ---------------------------------------------------------------------------

pub fn js_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => *b as i32 as f64,
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn js_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn de_num<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let v = Value::deserialize(d)?;
    let n = js_number(&v);
    Ok(if n.is_nan() { 0.0 } else { n })
}
fn de_bool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(js_truthy(&Value::deserialize(d)?))
}
fn de_str<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(js_string(&Value::deserialize(d)?))
}
fn de_opt_str<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match v {
        Value::Null => None,
        other => {
            let s = js_string(&other);
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        }
    })
}

/// Serializa f64 como entero si no tiene decimales (igual que JSON.stringify en JS)
fn ser_num<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}
fn ser_opt_num<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        None => s.serialize_none(),
        Some(x) => ser_num(x, s),
    }
}
fn is_false(b: &bool) -> bool {
    !*b
}

// ---------------------------------------------------------------------------
// Estructuras
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub center: String,
    pub course: String,
    pub student: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Module {
    pub code: String,
    pub name: String,
    #[serde(rename = "cWk", serialize_with = "ser_num")]
    pub c_wk: f64,
    #[serde(serialize_with = "ser_opt_num")]
    pub total: Option<f64>,
    pub color: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Slot {
    pub start: String,
    pub end: String,
}

impl Slot {
    pub fn key(&self) -> String {
        format!("{}-{}", self.start, self.end)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Absence {
    #[serde(default = "uid", deserialize_with = "de_str")]
    pub id: String,
    #[serde(default, deserialize_with = "de_str")]
    pub m: String,
    #[serde(default, deserialize_with = "de_str")]
    pub date: String,
    #[serde(default, deserialize_with = "de_num", serialize_with = "ser_num")]
    pub h: f64,
    #[serde(default, deserialize_with = "de_bool")]
    pub just: bool,
    #[serde(default, deserialize_with = "de_str")]
    pub note: String,
    #[serde(
        default,
        deserialize_with = "de_opt_str",
        skip_serializing_if = "Option::is_none"
    )]
    pub slot: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    #[serde(default = "uid", deserialize_with = "de_str")]
    pub id: String,
    #[serde(default, deserialize_with = "de_str")]
    pub title: String,
    #[serde(default, deserialize_with = "de_str")]
    pub m: String,
    #[serde(default = "kind_default", deserialize_with = "de_str")]
    pub kind: String,
    #[serde(default, deserialize_with = "de_str")]
    pub due: String,
    #[serde(default, deserialize_with = "de_bool")]
    pub done: bool,
    #[serde(rename = "noteId", default, deserialize_with = "de_str")]
    pub note_id: String,
    #[serde(
        default,
        deserialize_with = "de_bool",
        skip_serializing_if = "is_false"
    )]
    pub d1: bool,
    #[serde(
        default,
        deserialize_with = "de_bool",
        skip_serializing_if = "is_false"
    )]
    pub h1: bool,
    #[serde(
        default,
        deserialize_with = "de_bool",
        skip_serializing_if = "is_false"
    )]
    pub over: bool,
}

fn kind_default() -> String {
    "tarea".into()
}

impl Task {
    pub fn is_exam(&self) -> bool {
        self.kind == "examen"
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Note {
    pub id: String,
    pub m: String,
    #[serde(rename = "taskId", default, deserialize_with = "de_str")]
    pub task_id: String,
    pub title: String,
    pub text: String,
    pub color: String,
    pub pin: bool,
    pub created: String,
    pub updated: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct State {
    pub version: u32,
    pub lang: String,
    #[serde(rename = "entityLabel")]
    pub entity_label: String,
    pub profile: Profile,
    #[serde(serialize_with = "ser_num")]
    pub weeks: f64,
    #[serde(serialize_with = "ser_num")]
    pub limit: f64,
    #[serde(rename = "slotDur", serialize_with = "ser_num")]
    pub slot_dur: f64,
    pub mods: Vec<Module>,
    pub slots: Vec<Slot>,
    pub sched: BTreeMap<u32, Vec<String>>,
    pub abs: Vec<Absence>,
    pub tasks: Vec<Task>,
    pub notes: Vec<Note>,
}

impl State {
    pub fn lang(&self) -> Lang {
        Lang::from_code(&self.lang)
    }

    pub fn t<'a>(&self, k: &'a str) -> &'a str {
        i18n::t(self.lang(), k)
    }

    pub fn entity_name(&self) -> String {
        let e = self.entity_label.trim();
        if !e.is_empty() {
            e.to_string()
        } else {
            self.t("default_entity").to_string()
        }
    }

    pub fn entity_singular(&self) -> String {
        entity_singular_of(&self.entity_name())
    }

    pub fn slot_dur_or_60(&self) -> f64 {
        if self.slot_dur > 0.0 {
            self.slot_dur
        } else {
            60.0
        }
    }

    /// slotMinutes de state.js
    pub fn slot_minutes(&self, slot: &Slot) -> f64 {
        let diff = mins(&slot.end) - mins(&slot.start);
        if diff > 0 {
            diff as f64
        } else {
            self.slot_dur_or_60()
        }
    }

    pub fn mod_weekly_hours(&self, m: &Module) -> f64 {
        round2(m.c_wk * self.slot_dur_or_60() / 60.0)
    }

    pub fn mod_hours(&self, m: &Module) -> f64 {
        if let Some(t) = m.total {
            if t > 0.0 {
                return round2(t);
            }
        }
        round2(self.mod_weekly_hours(m) * self.weeks)
    }

    pub fn module(&self, code: &str) -> Option<&Module> {
        self.mods.iter().find(|m| m.code == code)
    }

    pub fn mod_color(&self, code: &str) -> String {
        self.module(code)
            .map(|m| m.color.clone())
            .unwrap_or_else(|| DEFAULT_COLOR.to_string())
    }

    pub fn sched_row(&self, dow: u32) -> &[String] {
        self.sched.get(&dow).map(|v| v.as_slice()).unwrap_or(&[])
    }

    // ---- recalcWeeklyClasses ----
    pub fn recalc_weekly_classes(&mut self, force_zero: bool) {
        let any = (1..=5).any(|d| self.sched_row(d).iter().any(|c| !c.is_empty()));
        if !any && !force_zero {
            return;
        }
        let counts: Vec<f64> = self
            .mods
            .iter()
            .map(|m| {
                (1..=5)
                    .map(|d| self.sched_row(d).iter().filter(|c| **c == m.code).count())
                    .sum::<usize>() as f64
            })
            .collect();
        for (m, c) in self.mods.iter_mut().zip(counts) {
            m.c_wk = c;
        }
    }

    // ---- sortSlots ----
    pub fn sort_slots(&mut self) {
        let mut order: Vec<usize> = (0..self.slots.len()).collect();
        order.sort_by(|a, b| self.slots[*a].start.cmp(&self.slots[*b].start));
        let new_slots: Vec<Slot> = order.iter().map(|i| self.slots[*i].clone()).collect();
        for d in 1..=5u32 {
            let old = self.sched.get(&d).cloned().unwrap_or_default();
            let row: Vec<String> = order
                .iter()
                .map(|i| old.get(*i).cloned().unwrap_or_default())
                .collect();
            self.sched.insert(d, row);
        }
        self.slots = new_slots;
    }
}

pub fn entity_singular_of(e: &str) -> String {
    let low = e.to_lowercase();
    let n = e.chars().count();
    if low.ends_with("es") && n > 4 {
        return e.chars().take(n - 2).collect();
    }
    if low.ends_with('s') && n > 3 {
        return e.chars().take(n - 1).collect();
    }
    e.to_string()
}

pub fn valid_hex(c: &str) -> bool {
    let b = c.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(|x| x.is_ascii_hexdigit())
}

pub fn default_state(lang: Lang) -> State {
    let d = |k: &str| i18n::t(lang, k).to_string();
    let mods = vec![
        Module {
            code: "MOD1".into(),
            name: d("def_mod1"),
            c_wk: 3.0,
            total: None,
            color: "#3b82f6".into(),
        },
        Module {
            code: "MOD2".into(),
            name: d("def_mod2"),
            c_wk: 2.0,
            total: None,
            color: "#10b981".into(),
        },
        Module {
            code: "MOD3".into(),
            name: d("def_mod3"),
            c_wk: 2.0,
            total: None,
            color: DEFAULT_COLOR.into(),
        },
    ];
    let sl = |a: &str, b: &str| Slot {
        start: a.into(),
        end: b.into(),
    };
    let slots = vec![
        sl("08:00", "09:00"),
        sl("09:00", "10:00"),
        sl("10:00", "11:00"),
        sl("11:30", "12:30"),
        sl("12:30", "13:30"),
    ];
    let row = |v: [&str; 5]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut sched = BTreeMap::new();
    sched.insert(1, row(["MOD1", "MOD2", "", "", ""]));
    sched.insert(2, row(["", "MOD1", "MOD3", "", ""]));
    sched.insert(3, row(["MOD2", "", "", "MOD1", ""]));
    sched.insert(4, row(["", "", "MOD3", "", ""]));
    sched.insert(5, row(["", "", "", "", ""]));
    let tomorrow = (Utc::now() + Duration::days(2))
        .format("%Y-%m-%dT%H:%M")
        .to_string();
    let tasks = vec![Task {
        id: uid(),
        title: d("def_task"),
        m: String::new(),
        kind: "tarea".into(),
        due: tomorrow,
        done: false,
        note_id: String::new(),
        d1: false,
        h1: false,
        over: false,
    }];
    State {
        version: SCHEMA_VERSION,
        lang: lang.code().into(),
        entity_label: d("default_entity"),
        profile: Profile::default(),
        weeks: 33.0,
        limit: 15.0,
        slot_dur: 60.0,
        mods,
        slots,
        sched,
        abs: vec![],
        tasks,
        notes: vec![],
    }
}

fn normalize_slot(v: &Value, dur: i32) -> Slot {
    match v {
        Value::String(s) => Slot {
            start: s.clone(),
            end: hhmm(mins(s) + dur),
        },
        _ => {
            let st = v
                .get("start")
                .map(js_string)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "08:00".into());
            let en = v
                .get("end")
                .map(js_string)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| hhmm(mins(&st) + dur));
            Slot { start: st, end: en }
        }
    }
}

/// migrateState de state.js
pub fn migrate_state(raw: &Value) -> State {
    let lang_code = raw.get("lang").and_then(|v| v.as_str()).unwrap_or("es");
    let lang = if Lang::is_valid(lang_code) {
        Lang::from_code(lang_code)
    } else {
        Lang::Es
    };
    let base = default_state(lang);

    let num_or = |v: Option<&Value>, def: f64| -> f64 {
        let n = v.map(js_number).unwrap_or(f64::NAN);
        if n.is_nan() || n == 0.0 {
            def
        } else {
            n
        }
    };
    let dur = num_or(raw.get("slotDur"), 60.0).clamp(10.0, 240.0);

    let slots: Vec<Slot> = match raw.get("slots").and_then(|v| v.as_array()) {
        Some(a) if !a.is_empty() => a.iter().map(|s| normalize_slot(s, dur as i32)).collect(),
        _ => base.slots.clone(),
    };

    let entity_label = raw
        .get("entityLabel")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| base.entity_label.clone());

    let prof = |k: &str| {
        raw.get("profile")
            .and_then(|p| p.get(k))
            .map(js_string)
            .unwrap_or_default()
    };
    let profile = Profile {
        center: prof("center"),
        course: prof("course"),
        student: prof("student"),
    };

    let weeks = num_or(raw.get("weeks"), base.weeks).max(1.0);
    let limit = num_or(raw.get("limit"), base.limit).clamp(1.0, 100.0);

    let entity_sing = entity_singular_of(&entity_label);
    let mods: Vec<Module> = match raw.get("mods").and_then(|v| v.as_array()) {
        Some(a) => a
            .iter()
            .filter_map(|m| {
                let cwk_v = if let Some(c) = m.get("cWk") {
                    js_number(c)
                } else {
                    m.get("wk").map(js_number).unwrap_or(f64::NAN)
                };
                let code = m
                    .get("code")
                    .map(js_string)
                    .unwrap_or_default()
                    .trim()
                    .to_uppercase();
                let mut name = m.get("name").map(js_string).unwrap_or_default();
                if name.is_empty() {
                    name = if code.is_empty() {
                        entity_sing.clone()
                    } else {
                        code.clone()
                    };
                }
                let total = match m.get("total") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(s)) if s.is_empty() => None,
                    Some(t) => {
                        let n = js_number(t);
                        if n.is_nan() {
                            None
                        } else {
                            Some(n.max(0.5))
                        }
                    }
                };
                let color = m
                    .get("color")
                    .and_then(|c| c.as_str())
                    .filter(|c| valid_hex(c))
                    .unwrap_or(DEFAULT_COLOR)
                    .to_string();
                if code.is_empty() {
                    return None;
                }
                Some(Module {
                    code,
                    name,
                    c_wk: if cwk_v.is_finite() {
                        cwk_v.max(0.0)
                    } else {
                        0.0
                    },
                    total,
                    color,
                })
            })
            .collect(),
        None => base.mods.clone(),
    };

    let raw_sched = raw.get("sched").filter(|v| v.is_object());
    let len = slots.len();
    let mut sched = BTreeMap::new();
    for d in 1..=5u32 {
        let src: Option<Vec<String>> = match raw_sched {
            Some(o) => o
                .get(d.to_string())
                .and_then(|v| v.as_array())
                .map(|a| a.iter().map(js_string).collect()),
            None => base.sched.get(&d).cloned(),
        };
        let row = src.unwrap_or_default();
        sched.insert(
            d,
            (0..len)
                .map(|i| row.get(i).cloned().unwrap_or_default())
                .collect::<Vec<_>>(),
        );
    }

    let abs: Vec<Absence> = raw
        .get("abs")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| serde_json::from_value(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    let tasks: Vec<Task> = raw
        .get("tasks")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| serde_json::from_value(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    let now = now_iso();
    let notes: Vec<Note> = raw
        .get("notes")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|n| {
                    let g = |k: &str| n.get(k).map(js_string).unwrap_or_default();
                    let id = {
                        let i = g("id");
                        if i.is_empty() {
                            uid()
                        } else {
                            i
                        }
                    };
                    let m = g("m");
                    let m = if mods.iter().any(|x| x.code == m) {
                        m
                    } else {
                        String::new()
                    };
                    let color = g("color");
                    let created = {
                        let c = g("created");
                        if c.is_empty() {
                            now.clone()
                        } else {
                            c
                        }
                    };
                    let updated = {
                        let u = g("updated");
                        if u.is_empty() {
                            created.clone()
                        } else {
                            u
                        }
                    };
                    Note {
                        id,
                        m,
                        task_id: g("taskId"),
                        title: g("title"),
                        text: g("text"),
                        color: if is_note_color(&color) {
                            color
                        } else {
                            "amarillo".into()
                        },
                        pin: n.get("pin").map(js_truthy).unwrap_or(false),
                        created,
                        updated,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    State {
        version: SCHEMA_VERSION,
        lang: lang.code().into(),
        entity_label,
        profile,
        weeks,
        limit,
        slot_dur: dur,
        mods,
        slots,
        sched,
        abs,
        tasks,
        notes,
    }
}

// ---------------------------------------------------------------------------
// Persistencia en disco (junto al .exe, o AppData si no hay permisos)
// ---------------------------------------------------------------------------

pub fn data_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let test = dir.join(".write_test");
            if std::fs::write(&test, b"").is_ok() {
                let _ = std::fs::remove_file(test);
                return dir.join("krono_data.json");
            }
        }
    }
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("com.krono.control");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("krono_data.json")
}

pub fn load_state() -> State {
    let path = data_path();
    if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            if v.get("mods").is_some() || v.get("sched").is_some() || v.get("lang").is_some() {
                return migrate_state(&v);
            }
        }
    }
    default_state(Lang::Es)
}

pub fn save_state(s: &State) -> Result<PathBuf, String> {
    let path = data_path();
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

// ---------------------------------------------------------------------------
// Fechas de la semana
// ---------------------------------------------------------------------------

/// getWeekDateStr: fecha YYYY-MM-DD del día de la semana (1=Lun..5=Vie) de la semana actual
pub fn week_date(target_dow: u32) -> NaiveDate {
    use chrono::Datelike;
    let now = Local::now().date_naive();
    let cur = now.weekday().number_from_monday() as i64; // Lun=1 ... Dom=7
    now + Duration::days(target_dow as i64 - cur)
}

/// Día actual con convención JS (0=Dom ... 6=Sáb)
pub fn js_dow() -> u32 {
    use chrono::Datelike;
    Local::now().weekday().num_days_from_sunday()
}

pub fn tasks_for_module_on_date<'a>(s: &'a State, code: &str, date: &str) -> Vec<&'a Task> {
    if code.is_empty() {
        return vec![];
    }
    s.tasks
        .iter()
        .filter(|t| !t.done && t.m == code && t.due.len() >= 10 && &t.due[..10] == date)
        .collect()
}

/// `left()` de schedule.js
pub fn left(lang: Lang, ms: i64) -> String {
    if ms < 0 {
        return i18n::t(lang, "overdue").to_string();
    }
    let m = ms / 60_000;
    let d = m / 1440;
    let h = (m % 1440) / 60;
    if d > 0 {
        format!("{}d {}h", d, h)
    } else if h > 0 {
        format!("{}h {}m", h, m % 60)
    } else {
        format!("{}m", m)
    }
}

// ---------------------------------------------------------------------------
// Texto de nota: sólo para tests/etiquetas
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_h_matches_js() {
        assert_eq!(fmt_h(2.0), "2");
        assert_eq!(fmt_h(1.5), "1.5");
        assert_eq!(fmt_h(0.05), "0.05");
        assert_eq!(fmt_h(2.10), "2.1");
        assert_eq!(fmt_h(0.0), "0");
    }

    #[test]
    fn entity_singular() {
        assert_eq!(entity_singular_of("Módulos"), "Módulo");
        assert_eq!(entity_singular_of("Subjects"), "Subject");
        assert_eq!(entity_singular_of("Mòduls"), "Mòdul");
        assert_eq!(entity_singular_of("Materias"), "Materia");
    }

    #[test]
    fn roundtrip_old_json() {
        let raw = r##"{"version":6,"lang":"es","entityLabel":"Módulos","profile":{"center":"","course":"","student":""},
        "weeks":33,"limit":15,"slotDur":60,
        "mods":[{"code":"m01","name":"Redes","cWk":3,"total":null,"color":"#3b82f6"},{"code":"M02","name":"BD","wk":2,"color":"zzz"}],
        "slots":["08:00",{"start":"09:00","end":"10:00"}],
        "sched":{"1":["M01","M02"],"2":["M01"]},
        "abs":[{"id":"a","m":"M01","date":"2026-01-02","h":1.5,"just":false,"note":"x","slot":"08:00-09:00"}],
        "tasks":[{"id":"t","title":"T","m":"M01","kind":"examen","due":"2026-01-05T10:00","done":false,"d1":1}],
        "notes":[{"id":"n","m":"M99","title":"A","text":"B","color":"zzz","pin":true,"created":"2026-01-01T00:00:00.000Z"}]}"##;
        let v: Value = serde_json::from_str(raw).unwrap();
        let s = migrate_state(&v);
        assert_eq!(s.mods[0].code, "M01");
        assert_eq!(s.mods[1].c_wk, 2.0);
        assert_eq!(s.mods[1].color, DEFAULT_COLOR);
        assert_eq!(
            s.slots[0],
            Slot {
                start: "08:00".into(),
                end: "09:00".into()
            }
        );
        assert_eq!(s.sched[&1], vec!["M01", "M02"]);
        assert_eq!(s.sched[&2], vec!["M01", ""]);
        assert_eq!(s.sched[&5], vec!["", ""]);
        assert_eq!(s.abs[0].slot.as_deref(), Some("08:00-09:00"));
        assert!(s.tasks[0].d1 && s.tasks[0].is_exam());
        assert_eq!(s.notes[0].m, "");
        assert_eq!(s.notes[0].color, "amarillo");
        let out = serde_json::to_string(&s).unwrap();
        assert!(out.contains("\"cWk\":3"));
        assert!(out.contains("\"noteId\""));
        assert!(!out.contains("3.0"));
    }

    #[test]
    fn hours_calc() {
        let s = default_state(Lang::Es);
        assert_eq!(s.mod_hours(&s.mods[0]), 99.0); // 3 clases × 60min × 33 semanas
        assert_eq!(left(Lang::Es, 90 * 60_000), "1h 30m");
        assert_eq!(left(Lang::Es, 26 * 3_600_000), "1d 2h");
    }
}
