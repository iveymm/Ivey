use anyhow::{Result, bail};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(Range<usize>),
    Block { open: usize, close: usize },
}

#[derive(Debug, Clone)]
pub struct Node {
    pub path: Vec<String>,
    pub key: Range<usize>,
    pub value: Value,
    pub conditional: bool,
}

impl Node {
    pub fn is(&self, path: &[&str]) -> bool {
        self.path.len() == path.len() && self.path.iter().zip(path).all(|(a, b)| a.eq_ignore_ascii_case(b))
    }
}

#[derive(Debug, Clone)]
enum Token {
    Open(usize),
    Close(usize),
    Text(Range<usize>),
    Condition,
}

fn toks(src: &[u8], escps: bool) ->  Result<Vec<Token>> {
    let mut out = Vec::new();
    let mut i = if src.starts_with(b"\xEF\xBB\xBF") { 3 } else { 0 };
    while i < src.len() {
        match src[i] {
            b'{' => {
                out.push(Token::Open(i));
                i += 1;
            }
            b'}' => {
                out.push(Token::Close(i));

                 i += 1;
            }
            b'/' if src.get(i + 1) == Some(&b'/') => {
                while i < src.len() && src[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                let beg = i;
                i += 1;
                loop {
                    match src.get(i) {
                        None => bail!("unterminated quote at byte {beg}"),
                        Some(b'\\') if escps => i += 2,
                        Some(b'"') => break,
                        Some(_) => i += 1,
                    }
                }
                i += 1;
                out.push(Token::Text(beg..i));
            }
            b'[' => {

                while i < src.len() && !matches!(src[i], b']' | b'\n') {
                    i += 1;
                }
                i = (i + 1).min(src.len());
                out.push(Token::Condition);
            }
            c if c.is_ascii_whitespace() || c ==   0 => i += 1,
            _ => {
                let beg = i;
                while i < src.len() && !src[i].is_ascii_whitespace() && !matches!(src[i], b'{' | b'}' | b'"') {
                    i += 1;
                }
                out.push(Token::Text(beg..i));
            }
        }
    }


    Ok(out)
}

fn prs1_w(src_2: &[u8], escps: bool) -> Result<Vec<Node>> {
    let mut nds: Vec<Node> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut p: Vec<String> = Vec::new();
    let mut tokens = toks(src_2, escps)?.into_iter().peekable();
    while let Some(toke) = tokens.next() {
        match toke {
            Token::Close(at) => {
                let Some(indx) = stack.pop() else { bail!("unexpected '}}' at byte {at}") };
                p.pop();
                if let Value::Block { close, .. } = &mut nds[indx].value {
                    *close = at;
                }
            }
            Token::Open(at) => bail!("'{{' without a key at byte {at}"),
            Token::Condition => {
                if let Some(last) = nds.last_mut() {
                    last.conditional = true;
                }
            }
            Token::Text(key) => {

                let mut cndtnl = false;
                while matches!(tokens.peek(), Some(Token::Condition)) {
                    tokens.next();
                    cndtnl = true;
                }
                let mut n = p.clone();
                n.push(txt1(src_2, &key).to_lowercase());
                let value2 = match tokens.next() {
                    Some(Token::Text(value2)) => Value::Text(value2),
                    Some(Token::Open(open)) => {
                        stack.push(nds.len());
                        p.clone_from(&n);
                        Value::Block { open, close: open }

                    }
                    _ => bail!("key at byte {} has no value", key.start),
                };
                nds.push(Node { path: n, key, value: value2, conditional: cndtnl });
            }
        }
    }
    if !stack.is_empty() {
        bail!("{} block(s) are never closed", stack.len());
    }
    Ok(nds)
}

pub fn prs1(xx: &[u8]) -> Result<Vec<Node>> {
    prs1_w(xx, false)
}

pub fn txt1(s: &[u8], rng: &Range<usize>) -> String {
    let x = &s[rng.clone()];
    let x = match x {
           [b'"', innr1 @ .., b'"'] => innr1,
        _ => x,
    };
    String::from_utf8_lossy(x).into_owned()
}

pub fn prs4(src_2: &[u8]) -> Result<Vec<(Vec<String>, String)>> {
    Ok(prs1_w(src_2, true)?
        .into_iter()
        .filter_map(|node| match &node.value {
            Value::Text(x) => {
                let value = txt1(src_2, x).replace("\\\\", "\\").replace("\\\"", "\"");
                Some((node.path, value))
            }
            Value::Block { .. } => None,
        })
        .collect())
}
