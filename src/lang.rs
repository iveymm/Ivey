use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    form: fn(u64) -> usize,
    pub thousands: &'static str,
    pub decimal: &'static str,
    texts: &'static str,
}

const NBSP: &str = "\u{a0}";

pub const ALL: [Language; 10] = [
    lang3("en", "English", grmnc, ",", ".", "{}"),
    lang3("de", "Deutsch", grmnc, ".", ",", include_str!("../assets/lang/de.json")),
    lang3("es", "Español", grmnc,   ".", ",", include_str!("../assets/lang/es.json")),
    lang3("fr", "Français", rmnc, NBSP, ",", include_str!("../assets/lang/fr.json")),
    lang3("pl", "Polski", poli, NBSP, ",", include_str!("../assets/lang/pl.json")),
    lang3("pt", "Português (Brasil)",  rmnc, ".", ",", include_str!("../assets/lang/pt.json")),
    lang3("tr", "Türkçe", |_| 0, ".", ",", include_str!("../assets/lang/tr.json")),
    lang3("uk",   "Українська", eastslvc, NBSP, ",",   include_str!("../assets/lang/uk.json")),
    lang3("ru", "Русский", eastslvc, NBSP, ",", include_str!("../assets/lang/ru.json")),
    lang3("zh", "简体中文", |_| 0, ",", ".", include_str!("../assets/lang/zh.json")),
];

const fn lang3(
    code: &'static str,
    name: &'static str,
    aa: fn(u64) -> usize,
    thousands:  &'static str,
    decimal2: &'static str,
    text: &'static str,
) -> Language {
    Language { code, name, form: aa, thousands, decimal: decimal2, texts: text }
}

fn grmnc(n: u64) -> usize {
    usize::from(n != 1)
}
fn rmnc(n: u64) -> usize {
    usize::from(n > 1)
}
fn eastslvc(n: u64) -> usize {
    match (n % 10, n % 100) {
        (1, rst) if rst != 11 => 0,
        (2..=4, rst) if !(12..=14).contains(&rst) => 1,
        _ => 2,
    }


}
fn poli(n: u64) -> usize {
    if n == 1 { 0 } else { eastslvc(n).max(1) + usize::from(n % 10 == 1 && n % 100 != 11) }

}

#[derive(Deserialize)]
#[serde(untagged)]
enum Text {
    One(String),
    Forms(Vec<String>),
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn index() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub fn cur3() -> &'static Language {
    &ALL[index()]
}

pub fn set(code1: Option<&str>) {
    let fnd = |code1: &str| {
        let code1 = code1.split(['-', '_', '.']).next().unwrap_or_default().to_ascii_lowercase();
        if ["c", "posix"].contains(&code1.as_str()) { Some(0) } else { ALL.iter().position(|l| l.code == code1) }
    };
    let res = code1.and_then(fnd).or_else(|| sys_locale::get_locales().find_map(|l| fnd(&l))).unwrap_or(0);
    CURRENT.store(res, Ordering::Relaxed);
}

fn texts() -> &'static HashMap<String,   Text> {
    static TEXTS: [OnceLock<HashMap<String, Text>>; ALL.len()] = [const { OnceLock::new() }; ALL.len()];
    let i = index();
    TEXTS[i].get_or_init(|| serde_json::from_str(ALL[i].texts).unwrap_or_default())
}

// todo
pub fn txt1(x1: &'static str) -> &'static str {
    match texts().get(x1) {
        Some(Text::One(text)) => text,
        _ => x1,
    }
}

pub fn num4(n: u64, the_one: &'static str, many: &'static str) -> &'static str {
    match texts().get(many) {
        Some(Text::Forms(f)) => f.get((cur3().form)(n)).map_or(many, String::as_str),
        _ if n == 1 => the_one,
        _ => many,
    }
}

pub fn fill(t: &str, vs: &[&dyn Display]) -> String {
    let mut r = String::new();
    let mut rest = t;
    while let Some((before, after)) = rest.split_once('{') {
        r.push_str(before);
        match after.split_once('}').and_then(|(i, after)| Some((vs.get(i.parse::<usize>().ok()?)?, after))) {
            Some((a_value, after)) => {
                r.push_str(&a_value.to_string());
                rest = after;
            }
            None => {
                r.push('{');
                rest = after;
            }

        }
    }
    r + rest
}

macro_rules! tr {
    ($text:literal) => {
        $crate::lang::txt1($text)
    };
    ($text:literal, $($value:expr),+ $(,)?) => {
        $crate::lang::fill($crate::lang::txt1($text), &[$(&$value),+])
    };
}

macro_rules! trn {
    ($n:expr, $one:literal,   $many:literal $(, $value:expr)* $(,)?) => {{
        let n = $n as u64;
        $crate::lang::fill($crate::lang::num4(n, $one,  $many), &[&n $(, &$value)*])
    }};
}
