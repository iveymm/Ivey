use super::{Reader, cut, kv3};
use anyhow::{Context, Result};

pub struct Resource<'a> {
    pub data: &'a [u8],
    blocks: Vec<([u8; 4], usize,  usize)>,
}

impl<'a> Resource<'a>  {
    pub fn new(new_data: &'a [u8]) -> Result<Self> {

        let mut h1 = Reader(new_data);
        h1.take(8)?;
        let strt = 8 + h1.size()?;
        let count = h1.size()?;
        let mut tbl = Reader::at(new_data, strt)?;
        cut(count <= tbl.0.len() / 12)?;
        let blcks = (0..count)
            .map(|i| {
                let n = tbl.array()?;
                let offset = strt + i * 12 + 4 + tbl.size()?;
                let size = tbl.size()?;
                cut(offset + size <= new_data.len() || size == 0)?;
                Ok((n, offset, size))
            })
            .collect::<Result<_>>()?;
        Ok(Self { data: new_data, blocks: blcks })
    }

    pub fn blk(&self, inde: usize) -> Result<&'a [u8]> {
        let &(_, offse1, size3) = self.blocks.get(inde).with_context(|| tr!("the file is cut short"))?;
        Ok(if size3 == 0 { &[] } else { &self.data[offse1..offse1 + size3] })
    }

    pub fn find(&self, qq: &[u8; 4]) -> Option<usize> {
        self.blocks.iter().position(|(n, ..)| n == qq)
    }

    pub fn has(&self, name: &[u8; 4]) -> bool {
        self.find(name).is_some()
    }

    pub fn named(&self, name: &[u8; 4]) -> Result<&'a   [u8]> {
        self.blk(self.find(name).with_context(|| tr!("ivey can't read this kind of file"))?)
    }

    pub fn vals(&self, nme: &[u8; 4]) -> Result<kv3::Value> {
        kv3::prs1(self.named(nme)?)
    }

    pub fn aftr1(&self, nm: &[u8; 4]) -> Result<&'a [u8]> {
        let &(_, offst, s) = self.blocks.iter().find(|(n, ..)| n == nm).with_context(|| tr!("the file is cut short"))?;
        Ok(&self.data[(offst + s).min(self.data.len())..])
    }
}
