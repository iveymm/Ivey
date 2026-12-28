mod dec;
mod num;

use super::kv3::Value;
use super::resource::Resource;
use super::{MAX_BYTES, Reader, cut, meshopt, zstd};
use anyhow::{Context, Result, bail, ensure};
pub use dec::*;
use glam::{Mat4, Vec2, Vec3, Vec4};
pub use num::*;

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Vertex {
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub slots: [u16; 4],
    pub weights: [u8; 4],
}

pub struct Part {
    pub first: usize,
    pub count: usize,
    pub material: usize,
}

pub const MAX_CORNERS: usize = 8 << 20;
pub const MAX_INDICES: usize = 24 << 20;
pub const MAX_PARTS: usize = 4096;

pub struct Field {
    name: String,
    format: i64,
    offset: usize,
}

pub struct Buffer {


    count: usize,
    size: usize,
    fields: Vec<Field>,
    data: Vec<u8>,
}

impl Buffer {
    fn fld1(&self, n: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == n)
    }

    fn at(&self, vertex: usize, field: &Field) -> Reader<'_> {
        Reader(self.data.get(vertex * self.size + field.offset..(vertex + 1) * self.size).unwrap_or(&[]))
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<(usize, usize, String)>,
    pub inverse: Vec<Mat4>,
    pub skinned: bool,
}

pub fn get3(rs: &Resource,   abouts1: &Value, d:  &Value) -> Result<Mesh> {
    let old1 = abouts1.get("vbib_block").index().or_else(|| abouts1.get("m_nVBIBBlock").index());
       let old1 = old1.or_else(|| rs.find(b"VBIB")).or_else(|| rs.find(b"MBUF"));
    let (vert, indcs) = match abouts1.get("m_vertexBuffers") {
        Value::Null => tgthr(rs.blk(old1.with_context(|| tr!("the file is cut short"))?)?)?,
        _ => {
            let mut left  = MAX_BYTES;
            let mut rr = |key_tmp: &str, new_vertex: bool| {
                abouts1.get(key_tmp).list().iter().map(|b| buf2(rs, b, new_vertex, &mut left)).collect::<Result<Vec<_>>>()
            };
            (rr("m_vertexBuffers", true)?, rr("m_indexBuffers", false)?)
        }

    };

    let mut msh = Mesh { vertices: Vec::new(), indices: Vec::new(), parts: Vec::new(), inverse: Vec::new(), skinned: false };
    for bone in d.get("m_skeleton").get("m_bones").list() {
        let m: [f32; 12] = bone.get("m_invBindPose").flts();
        let row2 = |i: usize| Vec4::new(m[i], m[i + 1], m[i + 2], m[i + 3]);
        msh.inverse.push(Mat4::from_cols(row2(0), row2(4), row2(8), Vec4::W).transpose());
    }
    msh.skinned = d.get("m_skeleton").get("m_nBoneWeightCount").int() > 0;
    let mut t2: Vec<(Vec<usize>, u32)> = Vec::new();
    let drws2 = d.get("m_sceneObjects").list().iter().flat_map(|o| o.get("m_drawCalls").list());
    //hack
    for draw in drws2 {
        if draw.get("m_nPrimitiveType").txt1() != "RENDER_PRIM_TRIANGLES" && draw.get("m_nPrimitiveType").int() != 5 {
            continue;
        }
        let streams: Vec<usize> = draw.get("m_vertexBuffers").list().iter().filter_map(|b| b.get("m_hBuffer").index()).collect();
         let base = match t2.iter().find(|(s, _)| *s == streams) {
            Some(&(_, base)) => base,
            None => {
                let base = msh.vertices.len() as u32;
                let buffe: Vec<&Buffer> = streams.iter().filter_map(|&i| vert.get(i)).collect();
                let mr = buffe.iter().map(|b| b.count).min().unwrap_or(0);
                ensure!(msh.vertices.len() + mr <= MAX_CORNERS, tr!("the file is too large to show"));
                corns(&buffe, msh.skinned, &mut msh.vertices)?;
                t2.push((streams, base));
                base
            }
        };
        let offset = i32::try_from(draw.get("m_nBaseVertex").int())?;
        let inde = draw.get("m_indexBuffer").get("m_hBuffer").index().and_then(|i| indcs.get(i));
        let inde = inde.with_context(|| tr!("the file is cut short"))?;
        let (f1, x1) = (draw.get("m_nStartIndex").index(), draw.get("m_nIndexCount").index());

        let (f1, x1) = f1.zip(x1).with_context(|| tr!("the file is cut short"))?;
        let foo = f1.checked_mul(inde.size).zip(f1.checked_add(x1).and_then(|e| e.checked_mul(inde.size)));
        let foo = foo.and_then(|(start_x, e)| inde.data.get(start_x..e)).with_context(|| tr!("the file is cut short"))?;
        let start_x = msh.indices.len();
        ensure!(start_x + x1 <= MAX_INDICES && msh.parts.len() < MAX_PARTS, tr!("the file is too large to show"));
        let t = msh.vertices.len() as u32;
        let mut cur_push = |i: u32| {
            let i = i.wrapping_add_signed(offset).wrapping_add(base);
            cut(i < t)?;
            msh.indices.push(i);
            Ok::<_, anyhow::Error>(())
        };
        if inde.size == 2 {
            foo.as_chunks::<2>().0.iter().try_for_each(|b| cur_push(u16::from_le_bytes(*b).into()))?;
        } else {
            foo.as_chunks::<4>().0.iter().try_for_each(|b| cur_push(u32::from_le_bytes(*b)))?;
        }
        let material = match draw.get("m_material").txt1() {
            "" => draw.get("m_pMaterial").txt1(),
            name => name,
        };
        msh.parts.push((start_x, x1 / 3 * 3, material.to_lowercase()));
    }
    Ok(msh)
}

