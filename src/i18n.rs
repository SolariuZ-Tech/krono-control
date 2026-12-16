//! Traducciones ES / EN / CA (equivalente a i18n.js). Tabla generada a partir del diccionario original.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
    Ca,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
            Lang::Ca => "ca",
        }
    }
    pub fn is_valid(c: &str) -> bool {
        matches!(c, "es" | "en" | "ca")
    }
    pub fn from_code(c: &str) -> Lang {
        match c {
            "en" => Lang::En,
            "ca" => Lang::Ca,
            _ => Lang::Es,
        }
    }
    fn idx(self) -> usize {
        match self {
            Lang::Es => 0,
            Lang::En => 1,
            Lang::Ca => 2,
        }
    }
}

const TABLE: &[(&str, &str, &str, &str)] = &[
    ("whats_new", "Novedades", "What's new", "Novetats"),
    (
        "update_title",
        "Actualizaciones",
        "Updates",
        "Actualitzacions",
    ),
    (
        "update_check_btn",
        "Buscar actualizaciones",
        "Check for updates",
        "Cercar actualitzacions",
    ),
    (
        "update_current",
        "Versión actual",
        "Current version",
        "Versió actual",
    ),
    (
        "update_checking",
        "Buscando actualizaciones…",
        "Checking for updates…",
        "Cercant actualitzacions…",
    ),
    (
        "update_uptodate",
        "Ya tienes la última versión.",
        "You already have the latest version.",
        "Ja tens l'última versió.",
    ),
    (
        "update_available",
        "Nueva versión disponible:",
        "New version available:",
        "Nova versió disponible:",
    ),
    (
        "update_download_btn",
        "Descargar e instalar",
        "Download and install",
        "Descarregar i instal·lar",
    ),
    (
        "update_downloading",
        "Descargando e instalando…",
        "Downloading and installing…",
        "Descarregant i instal·lant…",
    ),
    (
        "update_installed",
        "Actualización instalada. Reinicia la aplicación.",
        "Update installed. Restart the application.",
        "Actualització instal·lada. Reinicia l'aplicació.",
    ),
    (
        "update_restart_btn",
        "Reiniciar ahora",
        "Restart now",
        "Reiniciar ara",
    ),
    ("update_error", "Error:", "Error:", "Error:"),
    ("locale", "es-ES", "en-GB", "ca-ES"),
    ("default_entity", "Módulos", "Subjects", "Mòduls"),
    ("nav_abs", "Faltas", "Absences", "Faltes"),
    ("nav_sched", "Horario", "Schedule", "Horari"),
    ("nav_tasks", "Tareas", "Tasks", "Tasques"),
    ("nav_notes", "Notas", "Notes", "Notes"),
    ("nav_settings", "Ajustes", "Settings", "Ajustos"),
    ("saved", "Guardado", "Saved", "Desat"),
    (
        "saved_disk",
        "Guardado en disco",
        "Saved to disk",
        "Desat al disc",
    ),
    ("disk_err", "Error disco", "Disk error", "Error de disc"),
    ("hours", "Horas", "Hours", "Hores"),
    ("classes", "Clases", "Classes", "Classes"),
    ("just_short", "Justif.", "Excused", "Justif."),
    ("unjust_short", "Injust.", "Unexc.", "Injust."),
    (
        "note_opt",
        "Nota (opcional)",
        "Note (optional)",
        "Nota (opcional)",
    ),
    ("add", "Añadir", "Add", "Afegir"),
    (
        "abs_calendar",
        "Calendario de faltas",
        "Absence calendar",
        "Calendari de faltes",
    ),
    ("school_year", "Curso", "School year", "Curs"),
    ("today", "Hoy", "Today", "Avui"),
    ("week", "Semana", "Week", "Setmana"),
    ("title_ph", "Título...", "Title...", "Títol..."),
    ("task", "Tarea", "Task", "Tasca"),
    ("exam", "Examen", "Exam", "Examen"),
    ("new_note", "Nueva nota", "New note", "Nova nota"),
    ("lang_lbl", "Idioma:", "Language:", "Idioma:"),
    (
        "entity_lbl",
        "Llamar a materias:",
        "Call subjects:",
        "Anomenar matèries:",
    ),
    ("weeks_lbl", "Semanas:", "Weeks:", "Setmanes:"),
    ("limit_lbl", "Límite (%):", "Limit (%):", "Límit (%):"),
    (
        "class_min_lbl",
        "Clase (min):",
        "Class (min):",
        "Classe (min):",
    ),
    (
        "slot_dur_title",
        "Duración base de cada clase en minutos",
        "Base duration of each class in minutes",
        "Durada base de cada classe en minuts",
    ),
    (
        "data_folder",
        "Carpeta datos",
        "Data folder",
        "Carpeta dades",
    ),
    (
        "export_preset",
        "Exportar plantilla",
        "Export preset",
        "Exportar plantilla",
    ),
    (
        "export_json",
        "Exportar JSON",
        "Export JSON",
        "Exportar JSON",
    ),
    (
        "import_json",
        "Importar JSON",
        "Import JSON",
        "Importar JSON",
    ),
    (
        "import_preset",
        "Importar plantilla",
        "Import preset",
        "Importar plantilla",
    ),
    ("app_title", "Aplicación", "Application", "Aplicació"),
    (
        "profile_title",
        "Perfil y Centro (Plantilla)",
        "Profile & Institution (Preset)",
        "Perfil i Centre (Plantilla)",
    ),
    (
        "center_ph",
        "Centro educativo (opcional)",
        "School / Institution (optional)",
        "Centre educatiu (opcional)",
    ),
    (
        "course_ph",
        "Curso / Grupo (ej. 2º ASIX)",
        "Course / Group (e.g. CS Year 2)",
        "Curs / Grup (ex. 2n ASIX)",
    ),
    (
        "student_ph",
        "Alumno/a (opcional)",
        "Student (optional)",
        "Alumne/a (opcional)",
    ),
    ("mod_color", "Color", "Color", "Color"),
    (
        "code_ph",
        "Código (ej. M01)",
        "Code (e.g. M01)",
        "Codi (ex. M01)",
    ),
    ("mod_name_ph", "Nombre", "Name", "Nom"),
    ("cwk_ph", "c/sem", "c/wk", "c/set"),
    (
        "cwk_hours",
        "Cantidad de clases por semana",
        "Number of classes per week",
        "Quantitat de classes per setmana",
    ),
    ("tot_ph", "h total", "total h", "h total"),
    (
        "tot_hours_tip",
        "Vacío = cálculo automático",
        "Empty = automatic calculation",
        "Buit = càlcul automàtic",
    ),
    (
        "edit_sched_title",
        "Editar Horario Semanal (clic en hora para modificar)",
        "Edit Weekly Schedule (click time to modify)",
        "Editar Horari Setmanal (clic a l'hora per modificar)",
    ),
    ("add_slot", "+ Franja", "+ Slot", "+ Franja"),
    (
        "clear_sched",
        "Vaciar horario",
        "Clear schedule",
        "Buidar horari",
    ),
    ("cancel", "Cancelar", "Cancel", "Cancel·lar"),
    ("save", "Guardar", "Save", "Desar"),
    ("accept", "Aceptar", "OK", "D'acord"),
    ("understood", "Entendido", "Got it", "Entès"),
    ("confirm", "Confirmar", "Confirm", "Confirmar"),
    ("notice", "Aviso", "Notice", "Avís"),
    ("confirm_q", "¿Confirmar?", "Confirm?", "Confirmar?"),
    (
        "custom_color",
        "Personalizado…",
        "Custom…",
        "Personalitzat…",
    ),
    ("color", "Color", "Color", "Color"),
    ("ph_date", "Fecha", "Date", "Data"),
    ("ph_datetime", "Fecha y hora", "Date & time", "Data i hora"),
    ("ph_time", "Hora", "Time", "Hora"),
    ("now", "Ahora", "Now", "Ara"),
    ("done_btn", "Listo", "Done", "Fet"),
    ("general", "General", "General", "General"),
    ("all", "Todos", "All", "Tots"),
    ("edit_abs", "Editar falta", "Edit absence", "Editar falta"),
    ("date", "Fecha", "Date", "Data"),
    ("justified", "Justificada", "Excused", "Justificada"),
    ("note", "Nota", "Note", "Nota"),
    ("edit_exam", "Editar examen", "Edit exam", "Editar examen"),
    ("edit_task", "Editar tarea", "Edit task", "Editar tasca"),
    ("title", "Título", "Title", "Títol"),
    ("kind", "Tipo", "Type", "Tipus"),
    ("due_date", "Fecha límite", "Due date", "Data límit"),
    ("completed", "Completada", "Completed", "Completada"),
    (
        "cant_save",
        "No se puede guardar",
        "Cannot save",
        "No es pot desar",
    ),
    (
        "missing_title_date",
        "Falta el título o la fecha.",
        "Title or date is missing.",
        "Falta el títol o la data.",
    ),
    (
        "title_opt",
        "Título (opcional)",
        "Title (optional)",
        "Títol (opcional)",
    ),
    (
        "title_ex",
        "Ej. Normalización",
        "E.g. Normalization",
        "Ex. Normalització",
    ),
    (
        "note_ph",
        "Lo que ha explicado el profesor...",
        "What the teacher explained...",
        "El que ha explicat el professor...",
    ),
    ("pin_top", "Fijar arriba", "Pin to top", "Fixar a dalt"),
    ("edit_note", "Editar nota", "Edit note", "Editar nota"),
    (
        "empty_note",
        "La nota está vacía.",
        "The note is empty.",
        "La nota és buida.",
    ),
    (
        "del_note_q",
        "¿Eliminar esta nota?",
        "Delete this note?",
        "Vols eliminar aquesta nota?",
    ),
    (
        "del_note_t",
        "Eliminar nota",
        "Delete note",
        "Eliminar nota",
    ),
    ("delete", "Eliminar", "Delete", "Eliminar"),
    (
        "only_installed",
        "Disponible en la aplicación instalada.",
        "Available in the installed application.",
        "Disponible a l'aplicació instal·lada.",
    ),
    ("import_t", "Importar", "Import", "Importar"),
    (
        "invalid_file",
        "Archivo no válido.",
        "Invalid file.",
        "Fitxer no vàlid.",
    ),
    (
        "import_ok",
        "Datos importados correctamente.",
        "Data imported successfully.",
        "Dades importades correctament.",
    ),
    (
        "json_err",
        "Error al leer el JSON.",
        "Error reading JSON.",
        "Error en llegir el JSON.",
    ),
    ("sched_note", "Horario", "Schedule", "Horari"),
    (
        "cant_add",
        "No se puede añadir",
        "Cannot add",
        "No es pot afegir",
    ),
    (
        "missing_data",
        "Faltan datos",
        "Missing data",
        "Falten dades",
    ),
    (
        "put_code_name",
        "Pon código y nombre.",
        "Enter code and name.",
        "Posa el codi i el nom.",
    ),
    (
        "dup_code",
        "Código duplicado",
        "Duplicate code",
        "Codi duplicat",
    ),
    ("del_mod_t", "Eliminar", "Delete", "Eliminar"),
    (
        "dup_time",
        "Franja duplicada",
        "Duplicate slot",
        "Franja duplicada",
    ),
    (
        "clear_sched_q",
        "¿Vaciar todo el horario?\nLas materias y las faltas se conservan.",
        "Clear all items from the schedule?\nSubjects and absences will be kept.",
        "Vols buidar tot l'horari?\nLes matèries i les faltes es conserven.",
    ),
    (
        "clear_sched_t",
        "Vaciar horario",
        "Clear schedule",
        "Buidar horari",
    ),
    ("clear_btn", "Vaciar", "Clear", "Buidar"),
    ("overdue", "Vencida", "Overdue", "Vençuda"),
    ("done_pill", "Hecho", "Done", "Fet"),
    (
        "weekend_free",
        "Fin de semana libre",
        "Free weekend",
        "Cap de setmana lliure",
    ),
    ("in_class", "En clase:", "In class:", "A classe:"),
    ("end_at", "fin", "ends", "fi"),
    ("next_class", "Siguiente:", "Next:", "Següent:"),
    (
        "day_over",
        "Jornada terminada",
        "Day finished",
        "Jornada acabada",
    ),
    ("st_done", "Clase hecha", "Class done", "Classe feta"),
    (
        "st_now",
        "En esta clase",
        "In this class",
        "En aquesta classe",
    ),
    ("st_remaining", "quedan", "left", "queden"),
    ("st_starts_in", "Empieza en", "Starts in", "Comença en"),
    (
        "st_abs",
        "Falta registrada",
        "Absence logged",
        "Falta registrada",
    ),
    (
        "st_abs_just",
        "Falta justificada",
        "Excused absence",
        "Falta justificada",
    ),
    (
        "unjust_full",
        "Injustificadas",
        "Unexcused",
        "Injustificades",
    ),
    ("just_full", "Justificadas", "Excused", "Justificades"),
    ("th_total", "Total", "Total", "Total"),
    ("th_abs", "Faltas", "Absences", "Faltes"),
    ("th_prog", "Progreso", "Progress", "Progrés"),
    ("th_margin", "Margen", "Margin", "Marge"),
    ("global", "GLOBAL", "GLOBAL", "GLOBAL"),
    (
        "no_records",
        "Sin registros",
        "No records",
        "Sense registres",
    ),
    ("edit", "Editar", "Edit", "Editar"),
    ("del_tip", "Borrar", "Delete", "Esborrar"),
    ("absence_btn", "Falta", "Absence", "Falta"),
    (
        "no_classes_today",
        "Sin clases hoy",
        "No classes today",
        "Sense classes avui",
    ),
    (
        "no_pending_tasks",
        "Sin tareas pendientes",
        "No pending tasks",
        "Sense tasques pendents",
    ),
    ("th_color", "Color", "Color", "Color"),
    ("th_code", "Código", "Code", "Codi"),
    ("th_name", "Nombre", "Name", "Nom"),
    ("th_cwk", "c / sem", "c / wk", "c / set"),
    ("th_hwk", "h / sem", "h / wk", "h / set"),
    (
        "th_tot_fix",
        "h / total fija",
        "fixed total h",
        "h / total fixa",
    ),
    ("th_calc", "Total calc.", "Calc. total", "Total calc."),
    (
        "change_color",
        "Cambiar color",
        "Change color",
        "Canviar color",
    ),
    ("auto", "Auto", "Auto", "Auto"),
    ("th_start_time", "Inicio", "Start", "Inici"),
    ("th_end_time", "Fin", "End", "Fi"),
    ("rem_slot", "Quitar franja", "Remove slot", "Treure franja"),
    ("pin", "Fijar", "Pin", "Fixar"),
    ("unpin", "Desfijar", "Unpin", "Desfixar"),
    ("no_notes_prefix", "Sin notas", "No notes", "Sense notes"),
    (
        "no_notes_filter",
        " en este filtro",
        " in this filter",
        " en aquest filtre",
    ),
    (
        "no_notes_suffix",
        ". Pulsa «Nueva nota».",
        ". Click «New note».",
        ". Prem «Nova nota».",
    ),
    (
        "notif_1d",
        "Queda menos de 1 día",
        "Less than 1 day left",
        "Queda menys d'1 dia",
    ),
    (
        "notif_1h",
        "Queda menos de 1 hora",
        "Less than 1 hour left",
        "Queda menys d'1 hora",
    ),
    (
        "notif_over",
        "Plazo vencido",
        "Deadline passed",
        "Termini vençut",
    ),
    (
        "def_mod1",
        "Asignatura de ejemplo 1",
        "Example subject 1",
        "Assignatura d'exemple 1",
    ),
    (
        "def_mod2",
        "Asignatura de ejemplo 2",
        "Example subject 2",
        "Assignatura d'exemple 2",
    ),
    (
        "def_mod3",
        "Asignatura de ejemplo 3",
        "Example subject 3",
        "Assignatura d'exemple 3",
    ),
    (
        "def_task",
        "Ejemplo: Configurar mis materias y horario en Ajustes",
        "Example: Configure my subjects and schedule in Settings",
        "Exemple: Configurar els meus matèries i horari a Ajustos",
    ),
];

const DAYS: [&[&str]; 3] = [
    &["", "Lun", "Mar", "Mié", "Jue", "Vie"],
    &["", "Mon", "Tue", "Wed", "Thu", "Fri"],
    &["", "Dl", "Dt", "Dc", "Dj", "Dv"],
];

const MONTHS: [&[&str]; 3] = [
    &[
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    &[
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    &[
        "gener", "febrer", "març", "abril", "maig", "juny", "juliol", "agost", "setembre",
        "octubre", "novembre", "desembre",
    ],
];

const MON_S: [&[&str]; 3] = [
    &[
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ],
    &[
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    &[
        "gen", "feb", "mar", "abr", "mai", "jun", "jul", "ago", "set", "oct", "nov", "des",
    ],
];

const DOW: [&[&str]; 3] = [
    &["L", "M", "X", "J", "V", "S", "D"],
    &["M", "T", "W", "T", "F", "S", "S"],
    &["Dl", "Dt", "Dc", "Dj", "Dv", "Ds", "Dg"],
];

const COLORS: [&[(&str, &str)]; 3] = [
    &[
        ("amarillo", "Amarillo"),
        ("rosa", "Rosa"),
        ("verde", "Verde"),
        ("azul", "Azul"),
        ("naranja", "Naranja"),
        ("lila", "Lila"),
    ],
    &[
        ("amarillo", "Yellow"),
        ("rosa", "Pink"),
        ("verde", "Green"),
        ("azul", "Blue"),
        ("naranja", "Orange"),
        ("lila", "Purple"),
    ],
    &[
        ("amarillo", "Groc"),
        ("rosa", "Rosa"),
        ("verde", "Verd"),
        ("azul", "Blau"),
        ("naranja", "Taronja"),
        ("lila", "Lila"),
    ],
];

fn map() -> &'static HashMap<&'static str, [&'static str; 3]> {
    static M: OnceLock<HashMap<&'static str, [&'static str; 3]>> = OnceLock::new();
    M.get_or_init(|| {
        TABLE
            .iter()
            .map(|(k, es, en, ca)| (*k, [*es, *en, *ca]))
            .collect()
    })
}

/// Traducción por clave (si no existe en el idioma, cae a español; si no, devuelve la clave).
pub fn t<'a>(lang: Lang, k: &'a str) -> &'a str {
    match map().get(k) {
        Some(v) => {
            let s: &'static str = v[lang.idx()];
            if s.is_empty() {
                v[0]
            } else {
                s
            }
        }
        None => k,
    }
}

pub fn days(lang: Lang) -> &'static [&'static str] {
    DAYS[lang.idx()]
}
pub fn months(lang: Lang) -> &'static [&'static str] {
    MONTHS[lang.idx()]
}
pub fn mon_s(lang: Lang) -> &'static [&'static str] {
    MON_S[lang.idx()]
}
pub fn dow(lang: Lang) -> &'static [&'static str] {
    DOW[lang.idx()]
}
pub fn color_name(lang: Lang, key: &str) -> &'static str {
    COLORS[lang.idx()]
        .iter()
        .find(|c| c.0 == key)
        .map(|c| c.1)
        .unwrap_or("")
}

// --- Entradas que en JS eran funciones ---
pub fn dup_code_msg(lang: Lang, c: &str) -> String {
    match lang {
        Lang::Es => format!("Ya existe un elemento con el código \"{c}\"."),
        Lang::En => format!("An item with code \"{c}\" already exists."),
        Lang::Ca => format!("Ja existeix un element amb el codi \"{c}\"."),
    }
}
pub fn del_mod_q(lang: Lang, c: &str) -> String {
    match lang {
        Lang::Es => format!("¿Eliminar {c}?\nTambién se quitará del horario."),
        Lang::En => format!("Delete {c}?\nIt will also be removed from the schedule."),
        Lang::Ca => format!("Vols eliminar {c}?\nTambé es traurà de l'horari."),
    }
}
pub fn dup_time_msg(lang: Lang, t: &str) -> String {
    match lang {
        Lang::Es => format!("La franja \"{t}\" ya existe en el horario."),
        Lang::En => format!("The slot \"{t}\" already exists in the schedule."),
        Lang::Ca => format!("La franja \"{t}\" ja existeix a l'horari."),
    }
}

/// toLocaleDateString(locale) para una fecha (d, m, y)
pub fn fmt_locale_date(lang: Lang, y: i32, m: u32, d: u32) -> String {
    match lang {
        Lang::En => format!("{:02}/{:02}/{}", d, m, y),
        _ => format!("{}/{}/{}", d, m, y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup() {
        assert_eq!(t(Lang::Es, "nav_abs"), "Faltas");
        assert_eq!(t(Lang::En, "nav_abs"), "Absences");
        assert_eq!(t(Lang::Ca, "nav_abs"), "Faltes");
        assert_eq!(t(Lang::Es, "no_existe"), "no_existe");
        assert_eq!(days(Lang::En)[1], "Mon");
        assert_eq!(color_name(Lang::Ca, "amarillo"), "Groc");
    }
}
