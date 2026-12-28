use super::{MAX_BYTES,  Reader, cut};
use anyhow::{Result, ensure};

const GROUP: usize = 16;

pub fn verts(stuff: &[u8], co: usize, size: usize) -> Result<Vec<u8>> {
    ensure!((4..=256).contains(&size) && size.is_multiple_of(4), tr!("ivey can't read this kind of file"));
    cut(co.saturating_mul(size) <= MAX_BYTES)?;
    let mut stuff = Reader(stuff);
    let head = stuff.u8()?;
    let version = head & 0x0F;
    ensure!(head & 0xF0 == 0xA0 && version <= 1, tr!("ivey can't read this kind of file"));
    let new_tail = if version == 0 { size } else { size + size / 4 };
    cut(stuff.0.len() >= new_tail)?;
    let (_, en) = stuff.0.split_at(stuff.0.len() -  new_tail);
    let mut last = en[..size].to_vec();
    let channels = &en[size..];

    let mut o = vec![0; co * size];
    let block_x = ((8192 / size) & !(GROUP - 1)).min(256);
    let mut lanes1 = [const { [0u8; 256] }; 4];
    for o in o.chunks_mut(block_x * size) {
        let n = o.len() / size;
        let cntrl = if version == 0 { &[][..] } else  {  stuff.take(size / 4)? };
        for k in 0..size / 4 {
            for (j,   lane) in lanes1.iter_mut().enumerate() {
                let lane = &mut lane[..n.next_multiple_of(GROUP)];
                match cntrl.get(k).map(|c| c >> (j * 2) & 3) {
                    None => grps1(&mut stuff, lane, [0, 2, 4, 8])?,
                    Some(0) => grps1(&mut stuff, lane, [0, 1, 2, 4])?,
                    Some(1) => grps1(&mut stuff, lane, [1, 2, 4, 8])?,
                    Some(2) => lane.fill(0),
                    _ => lane[..n].copy_from_slice(stuff.take(n)?),
                }
            }
            let chann = channels.get(k).copied().unwrap_or(0);
            let at = k * 4;
            let mut befor2:  [u8; 4] = last[at..at + 4].try_into()?;
            let zigzag8 = |v: u8| (v >> 1) ^ (v & 1).wrapping_neg();
            let zgzg16 = |v: u16| (v >> 1) ^ (v & 1).wrapping_neg();
            for i in 0..n {
                let raw1 = [lanes1[0][i], lanes1[1][i], lanes1[2][i], lanes1[3][i]];
                befor2 = match chann & 3 {
                    0 => std::array::from_fn(|j| zigzag8(raw1[j]).wrapping_add(befor2[j])),
                    1 => {
                        let hlf = |j: usize| {
                            let v = zgzg16(u16::from_le_bytes([raw1[j], raw1[j + 1]]));
                            v.wrapping_add(u16::from_le_bytes([befor2[j], befor2[j + 1]])).to_le_bytes()
                        };
                        let (a, b) = (hlf(0), hlf(2));
                        [a[0], a[1], b[0], b[1]]
                    }
                    _ => {
                        let v = u32::from_le_bytes(raw1).rotate_right(u32::from(chann >> 4));
                        (v ^ u32::from_le_bytes(befor2)).to_le_bytes()
                    }
                };
                o[i * size + at..][..4].copy_from_slice(&befor2);
            }
        }
        last.copy_from_slice(&o[(n - 1) * size..]);
    }
    Ok(o)
}

fn grps1(stuff: &mut Reader, t2: &mut [u8],  bits: [u32; 4]) -> Result<()> {
    let hd = stuff.take((t2.len() / GROUP).div_ceil(4))?;


    for (i, t2) in t2.chunks_mut(GROUP).enumerate() {
        match bits[usize::from(hd[i / 4] >> (i % 4 * 2) & 3)] {
            0 => t2.fill(0),
            8 => t2.copy_from_slice(stuff.take(GROUP)?),
            bits => {
                let x1 = stuff.take(GROUP * bits as usize / 8)?;
                  let new_per = 8 / bits as usize;
                let e = (1u8 << bits) - 1;
                for (i, t2) in t2.iter_mut().enumerate() {
                    let byte3 = x1[i / new_per];
                    let shift_tmp = if bits == 1 { i % 8 } else  { 8 - bits as usize * (i % new_per + 1) };
                    let value = byte3 >> shift_tmp & e;
                    *t2 = if value == e { stuff.u8()? } else { value };
                }
            }
        }
    }
    Ok(())
}

pub fn tris(data: &[u8], count: usize) -> Result<Vec<u32>> {
    ensure!(count.is_multiple_of(3), tr!("ivey can't read this kind of file"));
    cut(count <= data.len().saturating_mul(3))?;
    let mut data = Reader(data);
    let hd = data.u8()?;
    //todo: check
    ensure!(hd & 0xF0 == 0xE0 && hd & 0x0F <= 1, tr!("ivey can't read this kind of file"));
    let shared = if hd & 0x0F == 1 { 13 } else { 15 };
    let codes = data.take(count / 3)?;
    cut(data.0.len() >= 16)?;
    let tbl = &data.0[data.0.len() - 16..];


    let (mut edgs, mut edg) = ([(0u32, 0u32); 16], 0usize);
    let (mut rcnt, mut vertex) = ([0u32; 16], 0usize);
    let (mut nx, mut prev) = (0u32, 0u32);
      let mut o = Vec::with_capacity(count);
    let number = |data: &mut Reader, prev: &mut u32| -> Result<u32> {
        let mut value = 0u32;

        for shift in (0..35).step_by(7) {
            let byte_tmp = data.u8()?;
            value |= u32::from(byte_tmp & 127) << shift;
            if byte_tmp < 128 {
                break;
            }
        }
        *prev = prev.wrapping_add((value >> 1) ^ (value & 1).wrapping_neg());
        Ok(*prev)
    };
    let frsh = |nx: &mut u32| {
        let n = *nx;
           *nx = nx.wrapping_add(1);
        n
    };
    for &c0 in codes {
        let mut keep_tmp = |v: u32| {
            rcnt[vertex] = v;
            vertex = (vertex + 1) & 15;
        };
        if c0 < 0xF0 {
            let (a, b) = edgs[edg.wrapping_sub(1 + usize::from(c0 >> 4)) & 15];
            let lw1 = c0 & 15;
            let c = if lw1 == 0 {
                let c = frsh(&mut nx);
                keep_tmp(c);

                c
            } else if lw1 < shared {
                rcnt[vertex.wrapping_sub(1 + usize::from(lw1)) & 15]
            } else {
                let c = if lw1 == 15 {
                    number(&mut data, &mut prev)?
                } else {
                    prev = prev.wrapping_add_signed(i32::from(lw1) * 2 - 27);
                    prev
                };
                keep_tmp(c);
                c
            };
            o.extend([a, b, c]);
            for pr1 in [(c, b), (a, c)] {
                edgs[edg] = pr1;
                edg = (edg + 1) & 15;
            }
            continue;
        }
        let common = c0 < 0xFE;
        let pr1 = if common { tbl[usize::from(c0 & 15)] } else { data.u8()? };
        let (hgh3, lw1) = (pr1 >> 4, pr1 & 15);
        if !common && pr1 == 0 {
            nx = 0;
        }
        let st = vertex;
        let mut a = 0;
        if c0 != 0xFF {
            a = frsh(&mut nx);
        }
        let aa = rcnt;
        let look = |back: u8| aa[st.wrapping_sub(back.into()) & 15];

        let mut b = if hgh3 == 0 { frsh(&mut nx) } else { look(hgh3) };
        let mut c = if lw1 == 0 { frsh(&mut nx) } else { look(lw1) };
        if c0 == 0xFF {
            a = number(&mut data, &mut prev)?;
        }
        if !common && hgh3 == 15 {
            b = number(&mut data, &mut prev)?;
        }
            if !common && lw1 == 15 {
            c = number(&mut data, &mut prev)?;
        }
        o.extend([a, b, c]);
        let mut keep_tmp = |v: u32| {

            rcnt[vertex] = v;
            vertex = (vertex + 1) & 15;
        };
        keep_tmp(a);
        if hgh3 == 0 || !common && hgh3 == 15 {
            keep_tmp(b);
        }
        if lw1 == 0 || !common && lw1 == 15 {
            keep_tmp(c);
        }
        for pr1 in [(b, a), (c, b), (a, c)] {
            edgs[edg] = pr1;
            edg = (edg + 1) & 15;
        }
    }
    Ok(o)
}
