//! Journal model. Callers supply wall-clock timestamps already converted to the display zone.
use crate::clean;
use serde_json::Value;
use std::collections::HashMap;
pub(super) const PER: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Status {
    Failed,
    HttpError,
    Recovered,
    Switched,
    Selected,
    Info,
}
impl Status {
    pub(super) fn failed(self) -> bool {
        matches!(self, Self::Failed | Self::HttpError)
    }
}
#[derive(Clone)]
pub(super) struct Entry {
    scope: String,
    pub(super) link: Option<String>,
    pub(super) via: Option<String>,
    pub(super) when: String,
    pub(super) kind: &'static str,
    pub(super) status: Status,
    pub(super) msg: String,
}
impl Entry {
    pub(super) fn from_router(e: &Value, when: String) -> Self {
        let mut row = Self::new(
            when,
            e["kind"].as_str().unwrap_or(""),
            e["text"].as_str().unwrap_or("—"),
        );
        if let Some(scope) = e["scope"].as_str() {
            row.scope = scope.to_owned()
        }
        match e["phase"].as_str() {
            Some("up") => row.status = Status::Recovered,
            Some("down") if row.status != Status::HttpError => row.status = Status::Failed,
            _ => {}
        }
        if row.scope == "route" && row.status == Status::Recovered {
            if let Some(name) = row
                .msg
                .strip_suffix(" снова доступен")
                .or_else(|| row.msg.strip_prefix("VPN восстановлен · через "))
            {
                row.msg = format!("VPN восстановлен · сервер «{name}»");
            }
        }
        row
    }
    pub(super) fn local(line: &str) -> Self {
        let (when, msg) = line.split_once("  ").unwrap_or(("—", line));
        Self::new(when.into(), "pc", msg)
    }
    pub(super) fn new(when: String, k: &str, m: &str) -> Self {
        let msg = clean(m).split_whitespace().collect::<Vec<_>>().join(" ");
        let s = msg.to_lowercase();
        let kind = match k {
            "vpn" => "VPN",
            "wan" => "Интернет",
            "service" => "Сервис",
            "pc" if s.starts_with("vpn") || s.starts_with("режим vpn") => "VPN",
            "pc" => "Windows",
            _ => "Система",
        };
        let status = if ["восстанов", "снова доступ", "снова на связи", "нормализ"]
            .iter()
            .any(|v| s.contains(v))
        {
            Status::Recovered
        } else if [
            "ошиб",
            "нет ответа",
            "не отвеча",
            "не прошли",
            "нет сигнала",
            "нет маршрута",
            "аварийн",
            "сбой",
            "недоступ",
            "потер",
            "перегрев",
            "не удалось",
            "http ",
        ]
        .iter()
        .any(|v| s.contains(v))
        {
            if s.contains("http ") {
                Status::HttpError
            } else {
                Status::Failed
            }
        } else if msg.contains('→') {
            Status::Switched
        } else if kind == "VPN" {
            Status::Selected
        } else {
            Status::Info
        };
        let mut row = Self {
            scope: String::new(),
            link: None,
            via: None,
            when,
            kind,
            status,
            msg,
        };
        row.identify(k);
        row
    }
    pub(super) fn matches(&self, f: usize) -> bool {
        match f {
            1 => self.status.failed(),
            2 => self.status == Status::Recovered,
            3 => self.kind == "VPN",
            4 => self.kind == "Сервис",
            _ => true,
        }
    }
}
impl Entry {
    pub(super) fn compact(&self) -> (&'static str, &str, String) {
        let code = match self.status {
            Status::Failed | Status::HttpError => "FAIL",
            Status::Recovered => "OK",
            Status::Switched | Status::Selected => "VPN",
            _ => "INFO",
        };
        let mut obj = self.kind;
        let mut msg = self.msg.as_str();
        match self.kind {
            "Сервис" => {
                if let Some((name, body)) = msg.split_once(' ') {
                    let (name, body) = if name == "OpenAI" && body.starts_with("API ") {
                        ("OpenAI API", &body[4..])
                    } else {
                        (name, body)
                    };
                    obj = name;
                    msg = body.trim_start_matches("· ");
                }
            }
            "VPN" if msg.starts_with("VPN восстановлен · сервер ") => {
                obj = "VPN";
                msg = msg.trim_start_matches("VPN восстановлен · сервер ");
            }
            "VPN" => {
                msg = msg
                    .strip_prefix("Режим VPN · ")
                    .or_else(|| msg.strip_prefix("VPN · "))
                    .unwrap_or(msg);
                if let Some((mode, rest)) = msg.split_once(" · ") {
                    match mode.to_lowercase().as_str() {
                        "авто" => {
                            obj = "Авто";
                            msg = rest
                        }
                        "вручную" => {
                            obj = "Вручную";
                            msg = rest
                        }
                        _ => {}
                    }
                }
            }
            "Windows" if msg.starts_with("Резервные копии роутера · ") => {
                obj = "Копия";
                msg = msg.trim_start_matches("Резервные копии роутера · ")
            }
            "Система" if msg == "Мониторинг роутера запущен" => {
                obj = "Роутер";
                msg = "Мониторинг запущен"
            }
            "Система" if msg == "Резервная копия создана" => {
                obj = "Копия";
                msg = "Создана на роутере"
            }
            "Система" if msg.starts_with("Подписка ") => {
                obj = "Подписка";
                msg = msg.trim_start_matches("Подписка ")
            }
            "Интернет" => obj = "WAN",
            _ => {}
        }
        let body = if self.kind == "VPN" && code == "VPN" {
            msg.split(" → ")
                .map(|part| part.split(" (").next().unwrap_or(part))
                .collect::<Vec<_>>()
                .join(" → ")
        } else if obj == "Копия" && msg.starts_with("сохранено на ПК ") {
            format!(
                "Сохранено на ПК · {}",
                msg.trim_start_matches("сохранено на ПК ")
            )
        } else if matches!(obj, "Подписка") || self.kind == "Сервис" {
            let mut chars = msg.chars();
            match chars.next() {
                Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        } else {
            msg.to_owned()
        };
        (code, obj, body)
    }
}

// Gregorian day ordinal. Only differences are used, so no platform epoch is needed.
pub(super) fn day_number(date: &str) -> Option<i64> {
    let mut parts = date.split('.');
    let day = parts.next()?.parse::<i64>().ok()?;
    let month = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
    let mut year = parts.next()?.parse::<u16>().ok()? as i64;
    if year < 100 {
        year += 2000;
    }
    if !(1601..=30827).contains(&year) || parts.next().is_some() {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let months = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=*months.get(month)?).contains(&day) {
        return None;
    }
    let y = year - 1;
    Some(y * 365 + y / 4 - y / 100 + y / 400 + months[..month].iter().sum::<i64>() + day)
}
fn duration(seconds: i64) -> String {
    match seconds {
        0..=59 => format!("{seconds} с"),
        60..=3599 => format!("{} мин {} с", seconds / 60, seconds % 60),
        _ => format!(
            "{} ч {} мин {} с",
            seconds / 3600,
            seconds % 3600 / 60,
            seconds % 60
        ),
    }
}
impl Entry {
    fn date(&self) -> &str {
        self.when.split_whitespace().next().unwrap_or("—")
    }
    pub(super) fn time(&self) -> &str {
        self.when.split_whitespace().nth(1).unwrap_or("—")
    }
    fn seconds(&self) -> Option<i64> {
        let mut t = self.time().split(':');
        let h = t.next()?.parse::<u8>().ok()?;
        let m = t.next()?.parse::<u8>().ok()?;
        let s = t.next()?.parse::<u8>().ok()?;
        if h >= 24 || m >= 60 || s >= 60 || t.next().is_some() {
            return None;
        }
        Some(
            day_number(self.date())? * 86400
                + i64::from(h) * 3600
                + i64::from(m) * 60
                + i64::from(s),
        )
    }
    fn identify(&mut self, k: &str) {
        let title = self
            .msg
            .split(" — ")
            .next()
            .unwrap_or("")
            .trim_start_matches("Pulse · ");
        if k == "pc" {
            if matches!(title, "Сервисы недоступны" | "Сервисы восстановлены")
            {
                self.kind = "Сервис";
                self.scope = format!(
                    "services:{}",
                    self.msg.split_once(" — ").map_or("", |(_, body)| body)
                );
                return;
            }
            for (scope, down, up) in [
                (
                    "router",
                    "Нет связи с роутером",
                    "Связь с роутером восстановлена",
                ),
                ("wan", "Нет доступа в интернет", "Интернет восстановлен"),
                (
                    "mihomo",
                    "Mihomo не отвечает",
                    "Связь с Mihomo восстановлена",
                ),
                ("route", "VPN недоступен", "VPN восстановлен"),
                ("sensor", "Нет показаний CPU", "Датчик CPU доступен"),
                ("heat", "Высокая температура CPU", "CPU остыл"),
                ("heat", "Сильный нагрев CPU", "CPU остыл"),
                ("guard", "Ошибка Fail-Open", "Fail-Open работает"),
                ("direct", "Аварийный режим", "Штатная маршрутизация"),
                ("ram", "Мало оперативной памяти", "Память освобождена"),
                ("disk", "Хранилище заполнено", "Место освобождено"),
            ] {
                if title == down || title == up {
                    self.scope = scope.into();
                    if scope == "route" || scope == "mihomo" {
                        self.kind = "VPN"
                    }
                    if title == down {
                        self.status = Status::Failed
                    } else {
                        self.status = Status::Recovered
                    }
                    return;
                }
            }
            if title == "Роутер перезагрузился" {
                self.status = Status::Info
            }
            return;
        }
        self.scope = match k {
            "wan" => "wan".into(),
            "vpn" if title.contains("Mihomo") => "mihomo".into(),
            "vpn" if self.status.failed() || self.status == Status::Recovered => "route".into(),
            "service" => format!("service:{}", self.compact().1),
            "system"
                if title.contains("маршрутизац")
                    || title.contains("Аварийный выход")
                    || title.contains("Fail-Open") =>
            {
                "direct".into()
            }
            "system" if title.contains("одписк") => "subscription".into(),
            _ => String::new(),
        };
    }
}
// Match before filtering and pagination. Keep the two event streams independent.
pub(super) fn correlate(rows: &mut [Entry]) {
    let mut pending: HashMap<String, Vec<usize>> = HashMap::new();
    for i in (0..rows.len()).rev() {
        let scope = rows[i].scope.clone();
        if scope.is_empty() {
            continue;
        }
        if rows[i].status.failed() {
            pending.entry(scope).or_default().push(i);
            continue;
        }
        if rows[i].status != Status::Recovered
            && !(scope == "subscription" && rows[i].status == Status::Info)
        {
            continue;
        }
        let Some(indices) = pending.remove(&scope) else {
            continue;
        };
        if scope == "subscription" {
            rows[i].status = Status::Recovered
        }
        let first = indices[0];
        for j in indices {
            let (Some(a), Some(b)) = (rows[j].seconds(), rows[i].seconds()) else {
                continue;
            };
            if b < a {
                continue;
            }
            let same = rows[i].date() == rows[j].date();
            let start = if same { rows[j].time() } else { &rows[j].when };
            let end = if same { rows[i].time() } else { &rows[i].when };
            let elapsed = duration(b - a);
            let info = format!("Восстановлено {end}  ·  Интервал {elapsed}");
            let back = format!("Сбой {start}  ·  Интервал {elapsed}");
            if scope == "route" && rows[i].msg.starts_with("VPN восстановлен · сервер ")
            {
                rows[j].via = Some(rows[i].msg.clone())
            }
            rows[j].link = Some(info);
            if j == first {
                rows[i].link = Some(back);
                if scope == "route" {
                    rows[i].via = Some(rows[j].msg.clone())
                }
            }
        }
    }
}
#[derive(Clone)]
pub(super) enum Slot {
    Date(String),
    Event(usize),
}
pub(super) fn layout(rows: &[Entry]) -> Vec<Vec<Slot>> {
    let mut pages = vec![vec![]];
    let mut date = None;
    for (i, row) in rows.iter().enumerate() {
        let need = if date == Some(row.date()) { 1 } else { 2 };
        if pages.last().unwrap().len() + need > PER {
            pages.push(vec![]);
            date = None
        }
        let page = pages.last_mut().unwrap();
        if date != Some(row.date()) {
            page.push(Slot::Date(row.date().into()));
            date = Some(row.date());
        }
        page.push(Slot::Event(i))
    }
    pages
}
pub(super) struct Journal {
    pub(super) rows: Vec<Entry>,
    pub(super) sheets: Vec<Vec<Slot>>,
}

impl Journal {
    // Match pairs in the full stream only. Filtering must not unpair a recovery.
    pub(super) fn filtered(&self, filter: usize) -> Self {
        let rows: Vec<_> = self
            .rows
            .iter()
            .filter(|e| e.matches(filter))
            .cloned()
            .collect();
        let sheets = layout(&rows);
        Self { rows, sheets }
    }

    pub(super) fn prepare(mut rows: Vec<Entry>, filter: usize) -> Self {
        correlate(&mut rows);
        rows.retain(|e| e.matches(filter));
        let sheets = layout(&rows);
        Self { rows, sheets }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_local_timestamps_do_not_overflow() {
        assert_eq!(day_number("29.02.1900"), None);
        assert_eq!(
            day_number("01.03.24").unwrap() - day_number("28.02.2024").unwrap(),
            2
        );
        assert_eq!(day_number("31.04.24"), None);
        for t in [
            "24:00:00",
            "10:60:00",
            "00:00:60",
            "9223372036854775807:01:02",
        ] {
            assert_eq!(
                Entry::local(&format!("01.01.2026 {t}  message")).seconds(),
                None
            );
        }
    }
    #[test]
    fn filter_preserves_recovery_for_local_failure_across_midnight() {
        let journal = Journal::prepare(
            vec![
                Entry::local("01.03.2024 00:00:01  Pulse · VPN восстановлен — ОК"),
                Entry::local("29.02.2024 23:59:59  Pulse · VPN недоступен — Сбой"),
            ],
            1,
        );
        assert_eq!(journal.rows.len(), 1);
        assert!(journal.rows[0].link.as_deref().unwrap().ends_with("2 с"));
    }
    #[test]
    fn phase_metadata_overrides_text() {
        let e = Entry::from_router(
            &serde_json::json!({"kind":"service","scope":"custom","phase":"up","text":"One HTTP 503"}),
            String::new(),
        );
        assert_eq!(e.status, Status::Recovered);
        assert_eq!(e.scope, "custom");
    }
}
