use super::kv3::{Value, turn};
use super::resource::Resource;
use super::{MAX_BONES, cut};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec3};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Local  {
    pub turn: Quat,
    pub at: Vec3,
    pub size: f32,
}

impl Local {
    pub fn mtx(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(self.size), self.turn, self.at)
    }
    fn towar(self, to: Self, t: f32) -> Self {

        Self { turn:  self.turn.slerp(to.turn, t), at: self.at.lerp(to.at, t), size: self.size + (to.size - self.size) * t }
    }
}

pub struct Skeleton {
    pub bones: Vec<Arc<str>>,
}

impl Skeleton {
    pub fn get3(data: &[u8]) -> Result<Self> {
        let data = Resource::new(data)?.vals(b"DATA")?;
        let bns_2 = data.get("m_boneIDs").list().iter().map(|v| v.txt1().to_lowercase().into()).collect();
        Ok(Self { bones: bns_2 })
    }
}

struct Track {
    still: Local,
    range: Vec3,
    size_range: f32,
    turns: bool,
    moves: bool,
    grows: bool,
}

pub struct Clip {
    pub skeleton: String,
    pub seconds: f32,
    pub additive: bool,
    tracks: Vec<Track>,
    frames: Vec<u16>,
    frame: usize,
    count: usize,
}

impl Clip {
    pub fn get3(buf: &[u8]) -> Result<Self> {
        let buf = Resource::new(buf)?.vals(b"DATA")?;
        let tracks: Vec<Track> = buf.get("m_trackCompressionSettings").list().iter().map(trck3).collect();
        let frame = tracks.iter().map(|t| usize::from(t.turns) * 3 + usize::from(t.moves) * 3 + usize::from(t.grows)).sum();
        let count = buf.get("m_nNumFrames").index().unwrap_or(0);
        let packed = buf.get("m_compressedPoseData").bytes();
        let offsets = buf.get("m_compressedPoseOffsets").list();
        ensure!(count > 0 && !tracks.is_empty(), tr!("the animation is empty"));
        cut(count <= offsets.len())?;
        ensure!(tracks.len() <= MAX_BONES && count.saturating_mul(frame) <= 32 << 20, tr!("the file is too large to show"));
        let mut frms = Vec::new();
        for offset in &offsets[..count] {
            let start = offset.index().unwrap_or(usize::MAX).saturating_mul(2);
            let bts3 = packed.get(start..start.saturating_add(frame * 2));
            cut(bts3.is_some())?;
            frms.extend(bts3.unwrap_or_default().as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)));
        }
        let seco = buf.get("m_flDuration").float();
        Ok(Self {
            skeleton: buf.get("m_skeleton").txt1().to_lowercase(),
            seconds: if seco.is_finite() { seco.clamp(0.0, 3600.0) } else { 0.0 },
            additive: buf.get("m_bIsAdditive").flg(),
            tracks,
            frames: frms,
            frame,
            count,
        })
    }

    pub fn bones(&self) -> usize {
        self.tracks.len()
    }

    pub fn pose(&self, time: f32) -> Vec<Local> {
        let la = self.count - 1;
        let at = if self.seconds > 0.0 { (time / self.seconds).clamp(0.0, 1.0) * la as f32 } else { 0.0 };
        let (first, pt) = ((at as usize).min(la), at.fract());
        let mut ps2 = self.frame(first);
        if pt > 0.0 && first < la {
            for (a, b) in ps2.iter_mut().zip(self.frame(first + 1)) {
                *a = a.towar(b, pt);
            }
        }
        ps2
    }

    // dont touch
    fn frame(&self, ii: usize) -> Vec<Local> {
        let mut y = &self.frames[ii * self.frame..][..self.frame];
        let mut n1 = |n: usize| {
            let (hd2, tail) = y.split_at(n);
            y = tail;
            hd2
        };
        let part_2 = |v: u16| f32::from(v) / 65535.0;
        self.tracks
            .iter()
            .map(|foo| {
                let mut bone = foo.still;
                if foo.turns {
                    bone.turn = unpk(n1(3));
                }
                if foo.moves {
                    let v = n1(3);
                    bone.at += Vec3::new(part_2(v[0]),   part_2(v[1]), part_2(v[2])) * foo.range;
                }
                if foo.grows {
                    bone.size += part_2(n1(1)[0]) * foo.size_range;
                }
                bone
            })
            .collect()
    }
}

fn trck3(v: &Value) -> Track {
    let range = |key: &str| {
        let range = v.get(key);
        let [start,  leng] = [range.get("m_flRangeStart"), range.get("m_flRangeLength")].map(Value::float);
        if start.is_finite() && leng.is_finite() { (start, leng) } else  { (0.0, 0.0) }
    };
    let [x, y, z] = ["m_translationRangeX", "m_translationRangeY", "m_translationRangeZ"].map(range);
    let size1 = range("m_scaleRange");
    Track {
        still: Local { turn: v.get("m_constantRotation").quat(), at: Vec3::new(x.0, y.0, z.0), size: size1.0 },
        range: Vec3::new(x.1, y.1, z.1),
        size_range: size1.1,
        turns: !v.get("m_bIsRotationStatic").flg(),
        moves: !v.get("m_bIsTranslationStatic").flg(),
        grows: !v.get("m_bIsScaleStatic").flg(),
    }
}

fn unpk(v: &[u16]) -> Quat {
    let sm = |v: u16| (f32::from(v & 0x7FFF) / 32767.0 * 2.0 - 1.0) * std::f32::consts::FRAC_1_SQRT_2;
    let [a, b, c] = [sm(v[0]), sm(v[1]), sm(v[2])];
    let w = (1.0 - a * a - b * b - c * c).max(0.0).sqrt();
    turn(match v[0] >> 14 & 2 | v[1] >> 15 {
        0 => [w, a, b, c],
        1 => [a, w, b, c],
        2 => [a, b, w, c],
        _ => [a,   b, c, w],
    })
}

