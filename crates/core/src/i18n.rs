//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    En = 0,
    Pl = 1,
    ZhCn = 2,
    ZhTw = 3,
}

impl Locale {
    pub const ALL: [Locale; 4] = [Locale::En, Locale::Pl, Locale::ZhCn, Locale::ZhTw];
    /// Locales that have a translation table.
    pub const TRANSLATED: [Locale; 3] = [Locale::Pl, Locale::ZhCn, Locale::ZhTw];
}

static LOCALE: AtomicU8 = AtomicU8::new(Locale::En as u8);

pub fn set_locale(l: Locale) {
    LOCALE.store(l as u8, Ordering::Relaxed);
}
pub fn locale() -> Locale {
    match LOCALE.load(Ordering::Relaxed) {
        1 => Locale::Pl,
        2 => Locale::ZhCn,
        3 => Locale::ZhTw,
        _ => Locale::En,
    }
}
pub fn set_polish(on: bool) {
    set_locale(if on { Locale::Pl } else { Locale::En });
}
pub fn polish() -> bool {
    locale() == Locale::Pl
}

fn parse(src: &'static str) -> HashMap<&'static str, &'static str> {
    src.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn table(l: Locale) -> Option<&'static HashMap<&'static str, &'static str>> {
    static PL: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static CN: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static TW: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    match l {
        Locale::En => None,
        Locale::Pl => Some(PL.get_or_init(|| parse(include_str!("pl.txt")))),
        Locale::ZhCn => Some(CN.get_or_init(|| parse(include_str!("zh_cn.txt")))),
        Locale::ZhTw => Some(TW.get_or_init(|| parse(include_str!("zh_tw.txt")))),
    }
}

pub fn tr(en: &'static str) -> &'static str {
    table(locale()).and_then(|t| t.get(en).copied()).unwrap_or(en)
}
pub fn known_in(l: Locale, en: &str) -> bool {
    table(l).is_some_and(|t| t.contains_key(en))
}
/// Whether every translated language has a text for this key.
pub fn known(en: &str) -> bool {
    Locale::TRANSLATED.iter().all(|l| known_in(*l, en))
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &'static str, many: &'static str, pl: [&'static str; 3]) -> String {
    let word = match locale() {
        Locale::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Locale::ZhCn | Locale::ZhTw => table(locale()).and_then(|t| t.get(many).copied()).unwrap_or(many),
        Locale::En => {
            if n == 1 {
                one
            } else {
                many
            }
        }
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn weekday(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => DAYS_PL[w % 7],
        Locale::ZhCn | Locale::ZhTw => DAYS_ZH[w % 7],
        Locale::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => SHORT_PL[w % 7],
        Locale::ZhCn | Locale::ZhTw => SHORT_ZH[w % 7],
        Locale::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => MONTHS_PL_NOM[i],
        Locale::ZhCn | Locale::ZhTw => MONTHS_ZH[i],
        Locale::En => MONTHS[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Locale::ZhCn | Locale::ZhTw => format!("{}月{}日{}", d.m, d.d, weekday(d.weekday())),
        Locale::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_locale(Locale::ZhCn);
        assert_eq!(tr("Close"), "关闭");
        assert_eq!(f(3), "3 个文件");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日星期四");
        set_locale(Locale::ZhTw);
        assert_eq!(tr("Close"), "關閉");
        assert_eq!(f(3), "3 個檔案");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日星期四");
        set_locale(Locale::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
