use super::*;

pub const CLOTH: i64 = 0x40_0008;
pub const MAX_PIXELS: usize  = 512 << 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blend {
    Solid,
    Holes,
    Glass,
    Glow,
}

pub struct Material {
    pub picture: Option<usize>,
    pub tint: Vec3,
    pub blend: Blend,
}

#[derive(Default)]
pub struct Shape {


    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<Part>,
    pub materials: Vec<Material>,
    pub pictures: Vec<Picture>,
}

pub struct Model {
    pub shape: Shape,
    pub points: Vec<Vertex>,
    pub missing: usize,
    pub bones: HashMap<Arc<str>, usize>,
    pub parents: Vec<Option<usize>>,
    pub order: Vec<usize>,
    pub rest: Vec<Local>,
    pub cloth: Vec<usize>,
    pub slots: Vec<(Option<usize>, Mat4)>,
    pub skeletons: Vec<String>,
    pub graphs: Vec<String>,
}

pub fn load(fi: &Files, name: &str) -> Result<Model> {
    let file_val = fi.get3(name)?;
    let res1 = Resource::new(&file_val)?;
    let dt = res1.vals(b"DATA")?;
    let txts2 = |k: &str| dt.get(k).list().iter().map(|v| v.txt1().to_lowercase()).collect::<Vec<_>>();

    let mut mdl = Model {
        shape: Shape::default(),
        points: Vec::new(),
        missing: 0,
        bones: HashMap::new(),
        parents: Vec::new(),
        order: Vec::new(),
        rest: Vec::new(),
        cloth: Vec::new(),
        slots: vec![(None, Mat4::IDENTITY)],
        skeletons: txts2("m_vecNmSkeletonRefs"),
        graphs: dt.get("m_animGraph2Refs").list().iter().map(|g| g.get("m_hGraph").txt1().to_lowercase()).collect(),
    };

    mdl.skeletons.sort();
    mdl.skeletons.dedup();
    mdl.skeletons.truncate(16);
    mdl.skel(dt.get("m_modelSkeleton"))?;
    let bnd3 = mdl.plcd(&mdl.rest);

    let mshs = meshe(fi, &res1, &dt)?;
    ensure!(!mshs.is_empty(), tr!("there is nothing to show in this model"));
    let (rmp, my_starts) = (dt.get("m_remappingTable").list(), dt.get("m_remappingTableStarts").list());
    let mut names: Vec<String> = Vec::new();
    for (number, mesh) in mshs {
        let start_2 = my_starts.get(number).and_then(Value::index).unwrap_or(0).min(rmp.len());
        let en = my_starts.get(number + 1).and_then(Value::index).unwrap_or(rmp.len()).clamp(start_2, rmp.len());
        let mut table = &rmp[start_2..en];
        if !mesh.skinned {
            table = &[];
        }
        let slot = mdl.slots.len() - 1;
         for (i, bone) in table.iter().enumerate() {
            let bone = bone.index().filter(|b| *b < bnd3.len());
            let own = mesh.inverse.get(i).filter(|m| mesh.inverse.len() == table.len() && m.is_finite());
            let inves1 = own.copied().or_else(|| Some(bnd3[bone?].inverse()).filter(|m| m.is_finite()));
              mdl.slots.push((bone, inves1.unwrap_or_default()));
        }
        let (corne3, t2) = (mdl.shape.vertices.len() as u32, mdl.shape.indices.len());
        ensure!(
            mdl.slots.len() <= MAX_SLOTS && mdl.shape.vertices.len() + mesh.vertices.len() <= mesh::MAX_CORNERS,
            tr!("the file is too large to show")
        );
        mdl.shape.vertices.extend(mesh.vertices.into_iter().map(|mut v| {
            for s in v.slots.iter_mut().filter(|s| **s > 0) {
                *s = if usize::from(*s) <= table.len() { *s + slot as u16 } else { 0 };
            }
            v
        }));
        mdl.shape.indices.extend(mesh.indices.into_iter().map(|i| i + corne3));
        for (first, cnt_2, mtrl) in mesh.parts {
            let mtrl = names.iter().position(|n| *n == mtrl).unwrap_or_else(|| {
                names.push(mtrl);
                names.len() - 1
            });
            mdl.shape.parts.push(Part { first: first + t2, count: cnt_2, material: mtrl });
        }
    }
    mdl.pincloth(&bnd3);
    mdl.pnt(fi, &names);
    let x1 = 1 + mdl.shape.indices.len() / 20_000;
    let pnts = mdl.shape.parts.iter().flat_map(|p| mdl.shape.indices[p.first..p.first + p.count].iter().step_by(x1));
    mdl.points = pnts.map(|&i| mdl.shape.vertices[i as usize]).collect();
    Ok(mdl)
}

pub fn meshe(files: &Files, tmp2: &Resource, buf: &Value) -> Result<Vec<(usize, Mesh)>> {
    let (x2, lvls) = (buf.get("m_refMeshGroupMasks").list(), buf.get("m_refLODGroupMasks").list());
    let shown = buf.get("m_nDefaultMeshGroupMask").int();
    let near = |i: usize| lvls.get(i).is_none_or(|m| m.int() & 1 != 0);
    let nrml = |i: usize| x2.get(i).is_none_or(|m| m.int() & shown != 0);

    let t2 = if tmp2.has(b"CTRL") { tmp2.vals(b"CTRL")? } else { Value::Null };
    let inside = t2.get("embedded_meshes").list();  // magic
    let n = |i: usize, about: &Value| about.get("m_nMeshIndex").index().or_else(|| about.get("mesh_index").index()).unwrap_or(i);
    let otsd = buf.get("m_refMeshes").list();
    let mut wanted: Vec<usize> = inside.iter().enumerate().map(|(i, about)| n(i, about)).collect();
    wanted.extend((0..otsd.len()).filter(|&i| !otsd[i].txt1().is_empty()));
      let pckd_2: Vec<usize> = wanted.iter().copied().filter(|&i| near(i) && nrml(i)).collect();
    let pckd_2 = if pckd_2.is_empty() { wanted.into_iter().filter(|&i| near(i)).collect() } else { pckd_2 };

     let mut out: Vec<(usize, Mesh)> = Vec::new();
     let fits = |out: &[(usize, Mesh)]| {
        let sm = |of: fn(&Mesh) -> usize| out.iter().map(|(_, m)| of(m)).sum::<usize>();
        let small = sm(|m| m.vertices.len()) <= mesh::MAX_CORNERS && sm(|m|  m.indices.len()) <= mesh::MAX_INDICES;
        ensure!(small && sm(|m| m.parts.len()) <= mesh::MAX_PARTS, tr!("the file is too large to show"));
        Ok(())
    };
    for (i, about) in inside.iter().enumerate().filter(|(i, about)| pckd_2.contains(&n(*i, about))) {
        let y = about.get("m_nDataBlock").index().or_else(|| about.get("data_block").index());
        let buf  =  kv3::prs1(tmp2.blk(y.with_context(|| tr!("the file is cut short"))?)?)?;
        out.push((n(i, about), mesh::get3(tmp2, about, &buf)?));
        fits(&out)?;
    }
    for (i, name) in otsd.iter().enumerate().filter(|(i, name)| pckd_2.contains(i) && !name.txt1().is_empty()) {
        let file = files.get3(&cmpld(name.txt1()))?;
        let tmp2 = Resource::new(&file)?;
        let buf = tmp2.vals(b"DATA")?;
        out.push((i, mesh::get3(&tmp2, &buf, &buf)?));
           fits(&out)?;
    }
    Ok(out)
}
