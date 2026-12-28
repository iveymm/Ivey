use super::*;

pub fn corns(bffrs: &[&Buffer], skinned: bool, out: &mut Vec<Vertex>) -> Result<()> {
    let count = bffrs.iter().map(|b| b.count).min().unwrap_or(0);
    let fnd = |name: &str| bffrs.iter().find_map(|b| Some((*b, b.fld1(name)?)));
    let at = fnd("POSITION").with_context(|| tr!("ivey can't read this kind of file"))?;
    let (nrml, uv) = (fnd("NORMAL"), fnd("TEXCOORD"));
    let (bone, thing) = (fnd("BLENDINDICES").filter(|_| skinned), fnd("BLENDWEIGHT"));
    out.reserve(count);
    for i in 0..count {
        let mut vertex = Vertex { at: fnt1(flts(&mut at.0.at(i, at.1), at.1.format)?), ..Vertex::default() };
        if let Some((buffer, tmp2)) = nrml {
            let mut r =   buffer.at(i, tmp2);
            vertex.normal = match tmp2.format {
                42 => pckdnrm(r.u32()?),
                28 => old_nrm(r.array()?),
                format => fnt1(flts(&mut r, format)?),
            };
        }
        if let Some((buffer, tmp2)) = uv {
            let uv = flts(&mut buffer.at(i, tmp2), tmp2.format)?;
            vertex.uv = fnt1(uv).truncate();
        }
        if let Some((buffer, tmp2)) = bone {
            let slts = whl4(&mut buffer.at(i, tmp2), tmp2.format)?;
              let mut p = [255.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            if let Some((buffer, tmp2)) = thing {
                let mut r = buffer.at(i, tmp2);
                p = match tmp2.format {
                    11 => r.array::<8>()?.map(f32::from),
                    format => {
                        let [a, b, c, d] = four(&mut r, format)?.to_array();
                        [a, b, c, d, 0.0, 0.0, 0.0, 0.0].map(|w| w * 255.0)
                    }
                };
            }
            let mut order: [usize; 8] = std::array::from_fn(|i| i);
            order.sort_by(|a, b| p[*b].total_cmp(&p[*a]));
            let sum1: f32 = order[..4].iter().map(|&i| p[i].max(0.0)).sum();
            for (n, &from) in order[..4].iter().enumerate() {
                vertex.slots[n] = slts[from].saturating_add(1);
                vertex.weights[n] = if sum1 > 0.0 { (p[from].max(0.0) / sum1 * 255.0).round() as u8 } else { 0 };
            }
        } else {
            vertex.weights[0] = 255;
        }
        out.push(vertex);
    }
    Ok(())
}

pub fn fnt1(v: Vec4) -> Vec3 {
    if v.is_finite() { v.truncate() } else { Vec3::ZERO }
}

pub fn flts(r: &mut Reader, f: i64) -> Result<Vec4> {
    four(r, f)
}

pub fn four(r: &mut Reader, frmt: i64) -> Result<Vec4> {
    let mut out = [0.0; 4];
    let mut fill2 = |n: usize, nxt_2: &mut dyn FnMut() -> Result<f32>| -> Result<()> {
        out[..n].iter_mut().try_for_each(|v| {
            let  _: () = *v = nxt_2()?;
            Ok(())
        })
    };

    match frmt {
        2 | 6 | 16 | 41 => {
            let n = match frmt {
                2 => 4,
                6 => 3,
                16 => 2,
                _ => 1,
            };
            fill2(n, &mut || Ok(f32::from_le_bytes(r.array()?)))?;
        }
        10 | 34 => fill2(if frmt == 10 { 4 } else  { 2 },  &mut || Ok(half(r.u16()?)))?,
        11 | 35 => fill2(if frmt == 11 { 4 } else { 2 }, &mut || Ok(f32::from(r.u16()?) / 65535.0))?,
        13 | 37 => fill2(if frmt == 13 { 4 } else { 2 }, &mut || Ok((f32::from(r.u16()? as i16) / 32767.0).max(-1.0)))?,
        28 => fill2(4, &mut || Ok(f32::from(r.u8()?) / 255.0))?,
        _ => bail!(tr!("ivey can't read this kind of file")),
    }
    Ok(Vec4::from_array(out))
}

pub fn whl4(r: &mut Reader, format: i64) -> Result<[u16; 8]> {
    let mut o = [0; 8];
    let (count, a1) = match format {
        30 => (4, false),
        12 => (8, false),
        38 => (2, true),
        14 => (4, true),
        4 => (8, true),
        _ => bail!(tr!("ivey can't read this kind of file")),
    };
    for slot in &mut o[..count] {
        *slot =  if a1 { r.u16()? } else { r.u8()?.into() };
    }
    Ok(o)
}

pub fn half(v: u16) -> f32 {
    let sg = if v & 0x8000 != 0 { -1.0 } else { 1.0 };
        let (power, y) = (i32::from(v >> 10 & 31), f32::from(v & 1023));
    sg * match power {
        0  => y * 2f32.powi(-24),
        31 => f32::NAN,
        _ => (1.0 + y / 1024.0) * 2f32.powi(power - 15),
    }
}

pub fn pckdnrm(v: u32) -> Vec3 {
    let p = |shft: u32| (v >> shft & 1023) as f32 / 1023.0 * 2.0 - 1.0;

    unf(p(12), p(22))
}

pub fn unf(x: f32, y: f32) -> Vec3 {
    let z = 1.0 - x.abs() - y.abs();
    let fold1 = (-z).clamp(0.0, 1.0);
    let be = |v: f32| if v >= 0.0 { v - fold1 } else { v + fold1 };
     Vec3::new(be(x), be(y), z).normalize_or(Vec3::Z)
}

pub fn old_nrm(v: [u8; 4]) -> Vec3 {
    let sg  = |v: f32| if v < 0.0 { (-v - 1.0, -1.0) } else { (v, 1.0) };
    let (x, back) = sg(f32::from(v[0]) - 128.0);
    let (y, _) = sg(f32::from(v[1]) - 128.0);
    let ((x, across),  (y, up)) = (sg(x - 64.0), sg(y - 64.0));
    let (x, y) = (x / 63.0, y / 63.0);
    Vec3::new(x   * across, y * up, (1.0 - x - y) * back).normalize_or(Vec3::Z)
}

