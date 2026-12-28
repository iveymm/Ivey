mod clip;
mod kv3;
mod mesh;
mod meshopt;
mod resource;
mod scene;
mod texture;

pub use mesh::Vertex;
pub use scene::{Blend, Files, Model, Motion, Shape, clps4, load, mdls3, mot3};

use anyhow::{Result, ensure};

const MAX_BONES: usize = 8192;
const MAX_BYTES: usize = 512 << 20;

fn cut(ok: bool) -> Result<()> {
       ensure!(ok, tr!("the file is cut short"));
    Ok(())
}

#[derive(Default)]
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn at(data: &'a [u8], o: usize) -> Result<Self> {
        cut(o <= data.len())?;
        Ok(Self(&data[o..]))
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        cut(n <= self.0.len())?;
        let (head, xx) = self.0.split_at(n);
        self.0 = xx;
        Ok(head)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into()?)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn size(&mut self) -> Result<usize> {
        let len1  = self.u32()? as usize;
        cut(len1 <= MAX_BYTES)?;
        Ok(len1)
    }
}

fn lz4(data: &[u8], sz: usize) -> Result<Vec<u8>> {
    cut(sz <= MAX_BYTES)?;
    let o = lz4_flex::block::decompress(data, sz)?;
    cut(o.len() ==   sz)?;
    Ok(o)
}

fn zstd(data2: &[u8], size: usize) -> Result<Vec<u8>> {
    cut(size <= MAX_BYTES)?;
    let mut ot = vec![0; size];
    let w = ruzstd::decoding::FrameDecoder::new().decode_all(data2,  &mut ot)?;
    cut(w   == size)?;
    Ok(ot)
}
