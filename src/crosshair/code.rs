use super::*;

pub const CODE: &str = "DL.";
pub const CODE_VERSION: u32 = 6712;

pub fn eng() -> base64::engine::GeneralPurpose {
    use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
    const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._";
    let alph = base64::alphabet::Alphabet::new(LETTERS).unwrap_or(base64::alphabet::STANDARD);
    GeneralPurpose::new(&alph, GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent))
}

pub fn vint(out:  &mut Vec<u8>, mut n: u32) {
    while n > 0x7f {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

pub fn pc1(out:   &mut Vec<u8>, b: &[u8]) {
    vint(out, b.len() as u32);
    out.extend(b);
}

pub fn strd(b: &[u8]) -> Vec<u8> {
    let len = b.len() as u32;
    let mut res = vec![0x28, 0xb5, 0x2f, 0xfd];

    res.push(0xa0);
    res.extend(len.to_le_bytes());
    res.extend(&(len << 3 | 1).to_le_bytes()[..3]);
    res.extend(b);
    res
}

pub struct Pieces<'a>(pub &'a [u8]);

impl<'a> Pieces<'a> {
    pub fn vint(&mut self) -> Option<u32> {
        let mut out3 = 0;
        for shft in (0..35).step_by(7) {
            let (frst, rest) = self.0.split_first()?;
            self.0 = rest;
            out3 |= u64::from(frst & 0x7f) << shft;
            if frst & 0x80 == 0 {
                return u32::try_from(out3).ok();
            }
        }
        None
    }

    pub fn next(&mut self) -> Option<(u32, &'a [u8])> {
        let tag_val = self.vint()?;
        let len = self.vint()? as usize;
        let (pc, rst) = self.0.split_at_checked(len)?;
        self.0 = rst;
        Some((tag_val, pc))
    }
}

pub fn get2(code: &str) -> Option<Crosshair> {
    let a_bytes = eng().decode(code).ok()?;
      let (head, arch) =  a_bytes.split_at_checked(6)?;
    let mut payload = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(arch).ok()?.take(1 << 16).read_to_end(&mut payload).ok()?;


    if head[..2] != [1, 1] || head[2..] != crc32fast::hash(&payload).to_le_bytes() {
        return None;
    }
    let (mut res, mut know) = (Crosshair::default(), false);
    let mut payload = Pieces(&payload);
    while let Some((tag, list)) = payload.next() {
        let mut list = Pieces(if tag == 2 { list } else { &[] });
        while let Some((_, entry)) = list.next() {
            let mut entry = Pieces(entry);
            let (Some((1, hash)), Some((2, vl1))) = (entry.next(), entry.next()) else { continue };
            let hash = Pieces(hash).vint();
               if let Some(i) = NAMES.iter().position(|(_, h)| Some(*h) == hash) {
                know |= res.set(i, &String::from_utf8_lossy(vl1));
            }
        }

    }
    know.then_some(res)
}

pub fn get3(text: &str) -> Option<Crosshair> {
    let my_letter = |c: char| c.is_ascii_alphanumeric() || "._=".contains(c);
    let cds = text.split(|c| !my_letter(c)).filter_map(|word| word.strip_prefix(CODE));
    if let Some(res) = cds.into_iter().find_map(get2) {
        return Some(res);
    }
    //???
    let (mut ret, mut known) = (Crosshair::default(), false);
    for cmd in text.split([';', '\n', '\r']) {

        let cln = cmd.replace(['"', '=', '\t'], " ");
        let mut p = cln.split_whitespace();
        let (Some(name), Some(v)) = (p.next(), p.next()) else { continue };
        let name = name.to_ascii_lowercase();
        let Some(name) = name.strip_prefix("citadel_").unwrap_or(&name).strip_prefix("crosshair_") else { continue };
        let name = if name == "pip_border" { "pip_outline_border" } else { name };
        let v = match v {
            "true" if name == "pip_outline_border" => "1",
            "false" if name == "pip_outline_border" => "0",
            v => v,
        };
        if let Some(i) = NAMES.iter().position(|(n, _)| *n == name) {
            known |= ret.set(i, v);
        }
    }
    known.then_some(ret)
}
