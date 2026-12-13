//! Langue des textes produits côté Rust (notifications de rappel). Fixée par
//! l'interface au démarrage (`set_language`), français d'ici là.

use std::sync::RwLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    PtBr,
}

static LANG: RwLock<Lang> = RwLock::new(Lang::Fr);

pub fn current() -> Lang {
    LANG.read().map_or(Lang::Fr, |l| *l)
}

/// Langue choisie dans l'interface : `fr`, `en` ou `pt_BR`.
#[tauri::command]
pub fn set_language(lang: &str) {
    let lang = match lang {
        "en" => Lang::En,
        "pt_BR" => Lang::PtBr,
        _ => Lang::Fr,
    };
    if let Ok(mut l) = LANG.write() {
        *l = lang;
    }
}

/// Textes des notifications de rappel.
pub struct ReminderTexts {
    pub now: &'static str,
    pub tomorrow: &'static str,
    pub untitled: &'static str,
    pub join: &'static str,
    pub open: &'static str,
    /// Heure de l'événement (`strftime`).
    pub time_format: &'static str,
    pub in_minutes: fn(u32) -> String,
    pub in_hours: fn(u32) -> String,
    pub in_hours_minutes: fn(u32, u32) -> String,
    pub in_days: fn(u32) -> String,
}

pub fn reminder_texts(lang: Lang) -> ReminderTexts {
    match lang {
        Lang::Fr => ReminderTexts {
            now: "Maintenant",
            tomorrow: "Demain",
            untitled: "(Sans titre)",
            join: "Rejoindre",
            open: "Ouvrir",
            time_format: "%H:%M",
            in_minutes: |m| format!("Dans {m} min"),
            in_hours: |h| format!("Dans {h} h"),
            in_hours_minutes: |h, m| format!("Dans {h} h {m:02}"),
            in_days: |d| format!("Dans {d} jours"),
        },
        Lang::En => ReminderTexts {
            now: "Now",
            tomorrow: "Tomorrow",
            untitled: "(No title)",
            join: "Join",
            open: "Open",
            time_format: "%-I:%M %p",
            in_minutes: |m| format!("In {m} min"),
            in_hours: |h| format!("In {h} h"),
            in_hours_minutes: |h, m| format!("In {h} h {m:02}"),
            in_days: |d| format!("In {d} days"),
        },
        Lang::PtBr => ReminderTexts {
            now: "Agora",
            tomorrow: "Amanhã",
            untitled: "(Sem título)",
            join: "Participar",
            open: "Abrir",
            time_format: "%H:%M",
            in_minutes: |m| format!("Em {m} min"),
            in_hours: |h| format!("Em {h} h"),
            in_hours_minutes: |h, m| format!("Em {h} h {m:02}"),
            in_days: |d| format!("Em {d} dias"),
        },
    }
}
