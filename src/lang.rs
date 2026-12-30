use fluent::{FluentArgs, FluentResource, concurrent::FluentBundle};
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use unic_langid::LanguageIdentifier;

mod keys {
    include!("lang_keys.rs");
}

pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub thousands: &'static str,
    pub decimal: &'static str,
    locale: &'static str,
    texts: &'static str,
}

const NBSP: &str = "\u{a0}";
pub const ALL: [Language; 10] = [
    lang3("en", "English", ",", ".", "en", include_str!("../assets/lang/en.ftl")),
    lang3("de", "Deutsch", ".", ",", "de", include_str!("../assets/lang/de.ftl")),
    lang3("es", "Español", ".", ",", "es", include_str!("../assets/lang/es.ftl")),
    lang3("fr", "Français", NBSP, ",", "fr", include_str!("../assets/lang/fr.ftl")),
    lang3("pl", "Polski", NBSP, ",", "pl", include_str!("../assets/lang/pl.ftl")),
    lang3("pt", "Português (Brasil)", ".", ",", "pt-BR", include_str!("../assets/lang/pt.ftl")),
    lang3("tr", "Türkçe", ".", ",", "tr", include_str!("../assets/lang/tr.ftl")),
    lang3("uk", "Українська", NBSP, ",", "uk", include_str!("../assets/lang/uk.ftl")),
    lang3("ru", "Русский", NBSP, ",", "ru", include_str!("../assets/lang/ru.ftl")),
    lang3("zh", "简体中文", ",", ".", "zh", include_str!("../assets/lang/zh.ftl")),
];

const fn lang3(
    code: &'static str,
    name: &'static str,
    thousands: &'static str,
    decimal: &'static str,
    locale: &'static str,
    texts: &'static str,
) -> Language {
    Language { code, name, thousands, decimal, locale, texts }
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static BUNDLES: [OnceLock<FluentBundle<FluentResource>>; ALL.len()] = [const { OnceLock::new() }; ALL.len()];
static PLAIN: [OnceLock<HashMap<&'static str, String>>; ALL.len()] = [const { OnceLock::new() }; ALL.len()];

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

fn bundle(i: usize) -> &'static FluentBundle<FluentResource> {
    BUNDLES[i].get_or_init(|| {
        let language = &ALL[i];
        let locale: LanguageIdentifier = language.locale.parse().expect("invalid locale identifier");
        let resource = FluentResource::try_new(language.texts.to_owned())
            .unwrap_or_else(|(_, errors)| panic!("invalid {} Fluent catalog: {errors:?}", language.code));
        let mut bundle = FluentBundle::new_concurrent(vec![locale]);
        bundle.set_use_isolating(false);
        bundle.add_resource(resource).unwrap_or_else(|errors| panic!("duplicate {} Fluent messages: {errors:?}", language.code));
        bundle
    })
}

fn id(key: &str) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in key.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    format!("msg-{hash:016x}")
}

fn render(i: usize, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
    let b = bundle(i);
    let msg = b.get_message(&id(key))?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let text = b.format_pattern(pattern, args, &mut errors).into_owned();
    if errors.is_empty() {
        Some(text)
    } else {
        eprintln!("invalid {} Fluent message {key:?}: {errors:?}", ALL[i].code);
        None
    }
}

fn translated(i: usize, key: &str, args: Option<&FluentArgs<'_>>) -> String {
    render(i, key, args).or_else(|| if i == 0 { None } else { render(0, key, args) }).unwrap_or_else(|| key.to_owned())
}

pub fn txt1(x1: &'static str) -> &'static str {
    let i = index();
    PLAIN[i]
        .get_or_init(|| keys::PLAIN_KEYS.iter().map(|&key| (key, translated(i, key, None))).collect())
        .get(x1)
        .map_or(x1, String::as_str)
}

fn legacy_fill(key: &str, vs: &[&dyn Display]) -> String {
    let mut result = String::new();
    let mut rest = key;
    while let Some((before, after)) = rest.split_once('{') {
        result.push_str(before);
        match after.split_once('}').and_then(|(i, after)| Some((vs.get(i.parse::<usize>().ok()?)?, after))) {
            Some((value, after)) => {
                result.push_str(&value.to_string());
                rest = after;
            }
            None => {
                result.push('{');
                rest = after;
            }
        }
    }
    result + rest
}

pub fn fill(key: &str, vs: &[&dyn Display]) -> String {
    let mut args = FluentArgs::new();
    for (i, value) in vs.iter().enumerate() {
        args.set(format!("arg{i}"), value.to_string());
    }
    let i = index();
    render(i, key, Some(&args))
        .or_else(|| if i == 0 { None } else { render(0, key, Some(&args)) })
        .unwrap_or_else(|| legacy_fill(key, vs))
}

pub fn plural(n: u64, one: &str, many: &str, vs: &[&dyn Display]) -> String {
    let mut args = FluentArgs::new();
    args.set("count", n);
    args.set("arg0", n.to_string());
    for (i, value) in vs.iter().enumerate() {
        args.set(format!("arg{}", i + 1), value.to_string());
    }
    let i = index();
    render(i, many, Some(&args)).or_else(|| if i == 0 { None } else { render(0, many, Some(&args)) }).unwrap_or_else(|| {
        let values: Vec<&dyn Display> = std::iter::once(&n as &dyn Display).chain(vs.iter().copied()).collect();
        legacy_fill(if n == 1 { one } else { many }, &values)
    })
}

macro_rules! tr {
    ($text:literal) => {
        $crate::lang::txt1($text)
    };
    ($text:literal, $($value:expr),+ $(,)?) => {
        $crate::lang::fill($text, &[$(&$value),+])
    };
}

macro_rules! trn {
    ($n:expr, $one:literal, $many:literal $(, $value:expr)* $(,)?) => {{
        let n = $n as u64;
        $crate::lang::plural(n, $one, $many, &[$(&$value),*])
    }};
}
