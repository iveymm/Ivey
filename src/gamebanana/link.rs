use super::*;

#[derive(Debug,  Clone, Copy, PartialEq)]
pub struct  Link {
    pub kind: Kind,
    pub id: u64,
    pub file: Option<u64>,
}

impl Link {
    pub fn addr(self) -> String {
        let file = self.file.map(|f| format!("#FileInfo_{f}")).unwrap_or_default();
        format!("{}{file}", self.kind.page(self.id))
    }
}

pub fn lnks4(text: &str) -> Vec<Link> {
    let mut o: Vec<Link> = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || "<>()[]\"',".contains(c)) {
        if let Some(lnk) = link(word)
            && !o.iter().any(|l| (l.kind, l.id, l.file) == (lnk.kind, lnk.id, lnk.file))
        {
            o.push(lnk);
        }
    }
    o
}

pub fn link(word:   &str) -> Option<Link> {
       let rest = word.strip_prefix("https://").or(word.strip_prefix("http://")).unwrap_or(word);
    let rest =  rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("gamebanana.com/")?;
    let (secti2, rest) = rest.split_once('/')?;
    let a1 = match secti2 {
        "mods" => Kind::Mod,
        "sounds" => Kind::Sound,
        _ => return None,
    };
    let n = |text: &str| text.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok();
    let f  = rest.split_once("#FileInfo_").and_then(|(_, f)| n(f));
    Some(Link { kind: a1, id: n(rest)?, file: f })
}

pub fn pln1(x2: &str) -> String {
    let mut out = String::new();
    let mut rest = x2;
    while let Some(c) = rest.chars().next() {
        if c == '<' {
            let end = rest.find('>').map_or(rest.len(), |i| i + 1);
            let tg = rest[1..end].trim_start_matches('/').to_lowercase();
            let name: String = tg.chars().take_while(char::is_ascii_alphanumeric).collect();
            if matches!(name.as_str(), "br" | "p" | "li" | "div" | "tr" | "h1" | "h2" | "h3" | "ul" | "ol") {
                out.push('\n');
            }
            rest = &rest[end..];
        } else if c == '&'
            && let Some(end) = rest.char_indices().take(10).find(|(_, c)| *c == ';').map(|(i, _)| i)
        {
            let dcdd_2 = match &rest[1..end] {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt"  => Some('>'),
                "quot" => Some('"'),
                "nbsp" => Some(' '),
                "apos" => Some('\''),
                cod => cod
                    .strip_prefix('#')
                    .and_then(|n| n.strip_prefix('x').map_or_else(|| n.parse().ok(), |hex_2| u32::from_str_radix(hex_2, 16).ok()))
                    .and_then(char::from_u32),
            };
            match dcdd_2 {
                Some(c) => out.push(c),
                None => out.push_str(&rest[..=end]),
            }
            rest = &rest[end + 1..];
        } else {
            out.push(if c == '\u{a0}' { ' ' } else { c });
             rest = &rest[c.len_utf8()..];
        }
    }
    let mut lines2: Vec<&str> = Vec::new();
    for cur_line in out.lines().map(str::trim) {
        if !cur_line.is_empty() || lines2.last().is_some_and(|l| !l.is_empty()) {
            lines2.push(cur_line);
        }
    }
    lines2.join("\n").trim().to_owned()
}

