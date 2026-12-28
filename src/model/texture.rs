use super::resource::Resource;
use super::{Reader, cut, lz4, zstd};
use anyhow::{Result, bail, ensure};
use glam::Vec3;

pub struct Picture {
    pub width: usize,
    pub height:  usize,
    pub pixels: Vec<u8>,
}

const WIDEST: usize = 1024;

pub fn get3(data: &[u8]) -> Result<Picture> {
    let rs = Resource::new(data)?;
    let x1 = rs.named(b"DATA")?;
    let mut r = Reader(x1);
    ensure!(r.u16()? ==  1, tr!("ivey can't read this kind of file"));
    r.take(18)?;
    let (width1, hght,  _dpth) = (usize::from(r.u16()?), usize::from(r.u16()?), r.u16()?);
    let (format, mips) = (r.u8()?, usize::from(r.u8()?));
    r.u32()?;
    ensure!(
        (1..=16384).contains(&width1)  && (1..=16384).contains(&hght) && (1..=16).contains(&mips),
        tr!("ivey can't read this kind of file")
    );
    let start = x1.len()  - r.0.len();
    let (new_offset, cnt) = (r.size()?, r.size()?);

    let (mut m, mut packe2) = (0, Vec::new());
    for i in 0..cnt.min(64) {
        let entry = start + new_offset + i * 12;
        let mut r =   Reader::at(x1, entry)?;
        let (kind, new_offset) = (r.u32()?, r.size()?);
        if kind == 4 {
            let at = entry + 4 + new_offset;


            let mut r = Reader::at(x1, at)?;
            m = r.u32()?;
            let (new_offset, cnt) = (r.size()?, r.size()?);
            let mut r = Reader::at(x1, at + 4 + new_offset)?; // fix
            packe2 = (0..cnt.min(16)).map(|_| r.size()).collect::<Result<_>>()?;
        }
    }

    let mut tail1   = Reader(rs.aftr1(b"DATA")?);
    let len1 = |mip1: usize| ((width1 >> mip1).max(1), (hght >> mip1).max(1));

    let  wante = (0..mips).find(|&mip1| len1(mip1).0.max(len1(mip1).1) <=  WIDEST).unwrap_or(mips - 1);
    let whl = match format {
        15..=18 | 29 | 30 => return ordnr(tail1.0),
        1 | 27 => (8, true),
        2 | 19..=21 => (16, true),
        3 | 32 | 33 => (1, false),
        4 | 28 => (4, false),
        22 => (2, false),
        _ => bail!(tr!("ivey can't read this kind of picture")),
    };
    let thing = |mip1: usize| {
        let (w, h) = len1(mip1);
        if whl.1 { w.div_ceil(4) * h.div_ceil(4) * whl.0 } else { w * h * whl.0 }
    };
    for mip1 in (wante + 1..mips).rev() {
        tail1.take(packe2.get(mip1).copied().unwrap_or_else(|| thing(mip1)))?;
    }
    let sz = thing(wante);
    let taken = tail1.take(packe2.get(wante).copied().unwrap_or(sz))?;
    let unpacked;
    let data = if taken.len() == sz || m == 0 {
        taken
    } else {
         unpacked = if m == 1 { lz4(taken, sz)? } else { zstd(taken, sz)? };
        &unpacked
    };
    cut(data.len() >= sz)?;
    let (w, h) = len1(wante);
    let y = w.max(h).div_ceil(WIDEST);
    let mut out = Picture { width: w.div_ceil(y), height: h.div_ceil(y), pixels: Vec::new() };
    out.pixels = vec![255; out.width * out.height * 4];
    if whl.1 {
        blks(data, format, whl.0, (w, h), y, &mut out);
    } else {
        let lines = data.chunks_exact(w * whl.0).take(h).step_by(y);
        let from = lines.flat_map(|linex| linex.chunks_exact(whl.0).step_by(y));
        for (out, p) in out.pixels.as_chunks_mut::<4>().0.iter_mut().zip(from) {
            match *p {
                [v] if format == 32 => out.copy_from_slice(&[255, 255, 255, v]),
                [v] => out.copy_from_slice(&[v, v, v, 255]),
                [v, a] => out.copy_from_slice(&[v, v, v, a]),
                [r, g, b, a] if format == 4 => out.copy_from_slice(&[r, g, b, a]),
                [b, g, r, a] => out.copy_from_slice(&[r, g, b, a]),
                _ => {}
            }
        }
    }
    Ok(out)
}

fn ordnr(data: &[u8]) -> Result<Picture> {
    let mut reade2 = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reade2.limits(limits);
    let mut img_2 = reade2.decode()?;
    if img_2.width().max(img_2.height()) > WIDEST as u32 {
        img_2 = img_2.thumbnail(WIDEST as u32, WIDEST as u32);
    }
    let img_2 = img_2.into_rgba8();
      Ok(Picture { width: img_2.width() as usize, height: img_2.height() as usize, pixels: img_2.into_raw() })
}

fn blks(data: &[u8], frmt: u8, sz: usize, (w, h): (usize, usize), step: usize, picture2: &mut Picture) {
    let a = w.div_ceil(4);
    for (i, block) in data.chunks_exact(sz).take(a * h.div_ceil(4)).enumerate() {
        let mut kek = [255u8; 64];
          match frmt {
            1 => bcdec_rs::bc1(block, &mut kek, 16),
            2 => bcdec_rs::bc3(block, &mut kek, 16),
            20 => bcdec_rs::bc7(block, &mut kek, 16),
            21 => {
                let mut tw = [0; 32];
                bcdec_rs::bc5(block, &mut tw, 8, false);  // fix
                for (kek, p) in kek.as_chunks_mut::<4>().0.iter_mut().zip(tw.as_chunks::<2>().0) {
                    kek[..3].copy_from_slice(&[p[0], p[1], 0]);
                }


            }
            27 => {
                let mut on = [0; 16];
                bcdec_rs::bc4(block, &mut on, 4, false);
                for (kek, v) in kek.as_chunks_mut::<4>().0.iter_mut().zip(on) {
                    kek[..3].fill(v);
                }
            }
            _ => {
                let mut light_x = [0f32; 48];
                bcdec_rs::bc6h_float(block, &mut light_x, 12, false);
                for (kek, p) in kek.as_chunks_mut::<4>().0.iter_mut().zip(light_x.as_chunks::<3>().0) {
                    for (kek, v) in kek.iter_mut().zip(p) {
                         *kek = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
                    }
                }
            }
        }
        let (x, y) = (i % a * 4, i / a * 4);

        for y in (y..h.min(y + 4)).filter(|y| y % step == 0) {
            for x in (x..w.min(x + 4)).filter(|x| x % step == 0) {
                let at = (y / step * picture2.width + x / step) * 4;
                picture2.pixels[at..at + 4].copy_from_slice(&kek[(y % 4  * 4 + x % 4) * 4..][..4]);
            }
        }
    }
}

impl Picture {
    pub fn tint(&mut self, mask: &Self, tint: Vec3) {
          let encdd = |v: f32| v.powf(1.0 / 2.2);
        for (i, pxl) in self.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % self.width * mask.width / self.width, i / self.width * mask.height / self.height);
            let p = f32::from(mask.pixels[(y * mask.width + x) * 4]) / 255.0;
            let by = Vec3::ONE.lerp(tint, p);
            for (v, by) in pxl.iter_mut().zip(by.to_array()) {
                *v = (f32::from(*v) * encdd(by)) as u8;
            }
        }
    }
}
