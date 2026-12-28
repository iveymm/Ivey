use super::*;

pub fn turn(q: [f32; 4]) -> Quat {
    let q = Quat::from_array(q);
    let le = q.length_squared();
    if le.is_finite() && le > 1e-6 { q.normalize() } else { Quat::IDENTITY }
}

#[derive(Default)]
pub struct Lanes<'a> {
    pub b1: Reader<'a>,
    pub b2: Reader<'a>,
    pub b4: Reader<'a>,
    pub b8: Reader<'a>,
}

impl<'a> Lanes<'a> {
    pub fn new(the_data:  &'a [u8], at: &mut usize, cnts: [usize; 4]) -> Result<Self> {
        let mut lanes = [&[][..]; 4];
        for (i, cnt) in cnts.into_iter().enumerate().filter(|(_, cnt)| *cnt > 0) {
            let size = 1 << i;
            let strt = at.next_multiple_of(size);
            *at = strt + cnt * size;
            lanes[i] = the_data.get(strt..*at).with_context(|| tr!("the file is cut short"))?;
        }
        let [b1, b2, b4, b8] = lanes.map(Reader);
        Ok(Self { b1, b2, b4, b8 })
    }
}

pub struct Parser<'a> {
    pub version: u32,
    pub strings: Vec<Arc<str>>,
    pub types: Reader<'a>,
    pub lengths: Reader<'a>,
    pub main: Lanes<'a>,
    pub  other: Lanes<'a>,
    pub blobs: std::vec::IntoIter<Vec<u8>>,
    pub left: usize,
}

pub fn prs1(my_data: &[u8]) -> Result<Value>  {
    let mut r = Reader(my_data);
    let magic = r.u32()?;
    let version = magic & 0xFF;
    ensure!(magic & 0xFFFF_FF00 == 0x4B56_3300 && (1..=5).contains(&version), tr!("ivey can't read this kind of file"));
    r.take(16)?;

    let mthd = r.u32()?;
    ensure!(mthd <= 2, tr!("ivey can't read this kind of file"));
    if version >= 2 {
        r.u32()?;
    }
    let mut cnts3 = [r.size()?, 0, r.size()?, r.size()?];
    let mut sec1 = [0; 4];
    let (mut t, mut x1, mut blob, mut the_obje) = (0, 0,  0, 0);
    let (mut size12, mut pckd1, mut size2, mut packed2, mut pk);
    (size2, packed2, pk) = (0, 0, 0);
    if version == 1 {
        size12 = r.size()?;
        pckd1 = r.0.len();
    } else {
        t = r.size()?;
        r.u32()?;
        size12 = r.size()?;
        pckd1 = r.size()?;
        pk = pckd1;
        x1 = r.size()?;
        blob = r.size()?;
    }
    if version >= 4 {
         cnts3[1] = r.size()?;
        r.u32()?;
    }
    if version >= 5 {
        size12 = r.size()?;
        pckd1 = r.size()?;
        size2 = r.size()?;
        packed2 = r.size()?;
        for bb in &mut sec1 {
            *bb = r.size()?;
        }
        r.u32()?;
        the_obje = r.size()?;
         r.take(8)?;
    }

    let unpck = |r: &mut Reader, packed: usize,  size: usize| match mthd  {
        0 => Ok(r.take(size)?.to_vec()),
        1 => lz4(r.take(packed)?, size),
        _ => zstd(r.take(packed)?, size),
    };
    let together = if version < 5 && mthd == 2 { blob } else { 0 };
    let firs  = unpck(&mut r, pckd1, size12 + together)?;
    let (firs, bloinsid) = firs.split_at(size12);
    let mut at = 0;
    let mut other = Lanes::new(firs, &mut at, cnts3)?;
    let strng = other.b4.size()?;
    cut(strng <= firs.len())?;
    ensure!(strng <= MAX_STRINGS && x1 <= MAX_STRINGS, tr!("the file is too large to show"));
    let y;
    let (tmp, tl, lengths, types) = if version >= 5 {
        y = unpck(&mut r, packed2, size2)?;
        let mut at = the_obje * 4;
        cut(at <= y.len())?;
        let lengths = Reader(&y[..at]);
        let tmp  = Lanes::new(&y, &mut at, sec1)?;
        let mut tl = Reader::at(&y, at)?;
        let types = Reader(tl.take(t)?);
        (Some(tmp),  tl, lengths, types)
    } else {
        if cnts3[3] == 0 {
            at = at.next_multiple_of(8);
        }
        (None, Reader::at(firs, at)?, Reader::default(), Reader(&[]))
    };
    let mut prsr2 = Parser {
        version,
        strings: Vec::with_capacity(strng),
        types,
        lengths,
        main: Lanes::default(),
        other: Lanes::default(),
        blobs: Vec::new().into_iter(),
        left: MAX_VALUES,
    };
    let mut tl = tl;
    {
        let txts = if version >=   5 { &mut other.b1 } else { &mut tl };
        let bfr = txts.0.len();
        for _ in 0..strng {
            let end = txts.0.iter().position(|b| *b == 0).with_context(|| tr!("the file is cut short"))?;
            prsr2.strings.push(String::from_utf8_lossy(txts.take(end)?).into());
            txts.take(1)?;
        }
        let u = bfr - txts.0.len();
        if version < 5 {
            let size =  if version == 1 { tl.0.len().checked_sub(4) } else { t.checked_sub(u) };
            prsr2.types = Reader(tl.take(size.with_context(|| tr!("the file is cut short"))?)?);
        }
    }
    match tmp {
        Some(tmp) => (prsr2.main, prsr2.other) = (tmp, other),
        None => prsr2.main = other,
    }
    if x1 > 0 {
        let mut sizes = Reader(tl.take(x1 *  4)?);
        cut(tl.u32()? == END)?;
        let mut blbs = Vec::with_capacity(x1);  // meh
        let mut hsh  = 0;
        // later
        for _ in 0..x1 {
            let size = sizes.size()?;
            hsh += size;
            cut(hsh <= blob)?;
            blbs.push(size);
        }
        let all = match mthd  {
            0 => r.take(hsh)?.to_vec(),
            1 => lz4frs(&mut r, &mut tl, &blbs)?,
            _ if version < 5 => bloinsid.to_vec(),
            _ if hsh == 0 => Vec::new(),
            _ => zstd(r.take(pk.checked_sub(pckd1 + packed2).with_context(|| tr!("the file is cut short"))?)?, hsh)?,
        };
        let mut all = Reader(&all);
        prsr2.blobs = blbs.into_iter().map(|size| Ok(all.take(size)?.to_vec())).collect::<Result<Vec<_>>>()?.into_iter();
    }
    let kind = prsr2.knd4()?;
    prsr2.val(kind, false, 0)
}

pub fn lz4frs(r: &mut Reader, sizes: &mut Reader, blobs: &[usize]) -> Result<Vec<u8>> {

    let mut out1: Vec<u8> = Vec::new();
    for new_blob in blobs {
        let abc = out1.len()   + new_blob;
        while out1.len() < abc {
            let arch = usize::from(sizes.u16()?);
            let frame = r.take(arch)?;
            let bef = &out1[out1.len().saturating_sub(64 << 10)..];
            let my_more = lz4_flex::block::decompress_with_dict(frame, (abc - out1.len()).min(16 << 10), bef)?;
            cut(!my_more.is_empty())?;
               out1.extend_from_slice(&my_more);
        }
    }
    Ok(out1)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Kind(pub u8);

impl Parser<'_> {
    pub fn knd4(&mut self) -> Result<Kind> {
        let a_byte = self.types.u8()?;
        if self.version < 3 {
            if a_byte & 0x80 != 0 {
                self.types.u8()?;
            }
            return Ok(Kind(a_byte  & 0x7F));
        }
        if a_byte & 0x80 != 0 {
            self.types.u8()?;
        }
        if a_byte & 0x40 != 0 {
            self.types.u8()?;
        }
        Ok(Kind(a_byte & 0x3F))
    }

    pub fn str13(&mut self) -> Result<Arc<str>> {
        let id = self.main.b4.u32()?;
        Ok(self.strings.get(id as usize).cloned().unwrap_or_default())
    }

    pub fn cnt(&mut self, c: usize) -> Result<usize> {
        self.left = self.left.checked_sub(c).with_context(|| tr!("the file is too large to show"))?;
        Ok(c)
    }

    pub fn val(&mut self, kind: Kind, o2: bool, depth: usize) -> Result<Value> {
        ensure!(depth < MAX_DEPTH, tr!("ivey can't read this kind of file"));
        let lns = if o2 { &mut self.other } else { &mut self.main };
        Ok(match kind.0 {
            1 => Value::Null,
            2 => Value::Bool(lns.b1.u8()? != 0),
            3 => Value::Int(i64::from_le_bytes(lns.b8.array()?)),
            4 => Value::Int(u64::from_le_bytes(lns.b8.array()?) as i64),
            5 => Value::Float(f64::from_le_bytes(lns.b8.array()?)),
            6 => Value::Text(self.str13()?),
            7 if self.version < 2 => {
                let size = self.main.b4.size()?;
                 Value::Bytes(self.main.b1.take(size)?.to_vec())
            }
            7 => Value::Bytes(self.blobs.next().with_context(|| tr!("the file is cut short"))?),
            8 => {
                let c = self.main.b4.size()?;
                let c =   self.cnt(c)?;
                cut(c <= self.types.0.len())?;
                let mut l =  Vec::with_capacity(c);
                for _ in 0..c {
                    let kind = self.knd4()?;
                    l.push(self.val(kind, false, depth + 1)?);
                }
                Value::List(l)
            }
            9 => {
                let c = if self.version >= 5 { self.lengths.size()? } else { self.main.b4.size()? };
                let c = self.cnt(c)?;
                cut(c <= self.types.0.len())?;
                let mut map_x = Vec::with_capacity(c);
                for _ in 0..c   {
                    let kind = self.knd4()?;
                    let name = self.str13()?;

                    map_x.push((name, self.val(kind, false, depth + 1)?));
                }
                Value::Map(map_x)
            }

            10 | 24 | 25 => {
                let c = if kind.0 == 10 { self.main.b4.size()? } else { self.main.b1.u8()?.into() };
                let c  = self.cnt(c)?;
                let inner_2 = self.knd4()?;
                let mut l = Vec::new();
                for _ in 0..c {
                    l.push(self.val(inner_2, kind.0 == 25, depth + 1)?);
                }
                Value::List(l)
            }
            11 => Value::Int(i32::from_le_bytes(lns.b4.array()?).into()),
            12 => Value::Int(lns.b4.u32()?.into()),
            13 => Value::Bool(true),
            14 => Value::Bool(false),
            15 | 26 => Value::Int(0),
            16 | 27 => Value::Int(1),
            17 => Value::Float(0.0),
            18 => Value::Float(1.0),
            19 => Value::Float(f32::from_le_bytes(lns.b4.array()?).into()),
            20 => Value::Int(i16::from_le_bytes(lns.b2.array()?).into()),
            21 => Value::Int(lns.b2.u16()?.into()),
            22 => Value::Int((lns.b1.u8()? as i8).into()),
            23 => Value::Int(lns.b1.u8()?.into()),
            _ => bail!(tr!("ivey can't read this kind of file")),
        })
    }
}
