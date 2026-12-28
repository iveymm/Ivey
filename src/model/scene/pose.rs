use super::*;

impl Model {
    pub fn skel(&mut self, qq: &Value) -> Result<()> {
        let na = qq.get("m_boneName").list();
        let  [parents, plac, turns, sizes] =
            ["m_nParent", "m_bonePosParent", "m_boneRotParent", "m_boneScaleParent"].map(|k| qq.get(k).list());
        ensure!(na.len() <= MAX_BONES, tr!("the file is too large to show"));
        cut(na.len() == parents.len() && na.len() == plac.len() && na.len() == turns.len())?;
        for (i, name) in na.iter().enumerate() {
              self.bones.entry(name.txt1().to_lowercase().into()).or_insert(i);
            let len1 = sizes.get(i).map_or(1.0, Value::float);
            self.rest.push(Local {

                at: plac[i].vec3(),
                turn: turn(turns[i].flts()),
                size: if len1.is_finite() { len1 } else { 1.0 },
            });
            self.parents.push(parents[i].index().filter(|p| *p < na.len() && *p != i));
        }
        let new_flags = qq.get("m_nFlag").list();
        let cloth = |i: &usize| new_flags.get(*i).is_some_and(|f| f.int() & CLOTH == CLOTH) && self.parents[*i].is_none();
        self.cloth =   (0..na.len()).filter(cloth).collect();
        self.sort();
        Ok(())
    }

    pub fn sort(&mut self) {
        let coun = self.parents.len();
        self.order.clear();
        let mut dn = vec![false; coun];
        while self.order.len() < coun {
            let before = self.order.len();
            for i in 0..coun {
                if !dn[i] && self.parents[i].is_none_or(|p| dn[p]) {
                    dn[i] = true;
                    self.order.push(i);
                }

            }
            if self.order.len() == before {
                let s = dn.iter().position(|d| !d).unwrap_or(0);
                self.parents[s] = None;
            }
        }
    }

    pub fn pincloth(&mut self, bind: &[Mat4]) {
        if self.cloth.is_empty() {
            return;
        }
        let mut loose = vec![false; bind.len()];
        for &i in &self.order {
            loose[i] =  self.parents[i].map_or(self.cloth.contains(&i), |p| loose[p]);
        }
        let mut s: HashMap<usize, HashMap<usize, u64>> = HashMap::new();
        for v in &self.shape.vertices {
            let plls = v.slots.iter().zip(v.weights).filter(|(_, w)| *w > 0);
            let plls: Vec<_> = plls.filter_map(|(a_slot, w)| Some((self.slots[usize::from(*a_slot)].0?, w))).collect();
            for &(clth, a)   in plls.iter().filter(|(bone1, _)| loose[*bone1]) {
                for &(ot, b) in plls.iter().filter(|(ot, _)| *ot != clth) {
                    *s.entry(clth).or_default().entry(ot).or_default() +=   u64::from(a.min(b));
                }
            }
        }
        let mut anchors: HashMap<usize, usize> = HashMap::new();
        for _ in 0..64  {
            let next = |clth: &usize| {
                let nr = s.get(clth)?.iter();
                let nr = nr.filter_map(|(o, pll1)| Some((if loose[*o] { *anchors.get(o)? } else  { *o }, *pll1, *o)));
                 let x2 = nr.max_by_key(|(_, pll1, o)| (!loose[*o], *pll1, std::cmp::Reverse(*o)))?;
                Some((*clth,  x2.0))
            };
            let mr3: Vec<_> =  s.keys().filter(|c| !anchors.contains_key(c)).filter_map(next).collect();
            if mr3.is_empty() {
                break;
            }
            anchors.extend(mr3);
        }
        let plvs = self.bones.get("pelvis").copied().filter(|b| !loose[*b]);
        for &root2 in &self.cloth {
            let Some(anchr) = anchors.get(&root2).copied().or(plvs) else { continue };
            let (size, a1, at) = (bind[anchr].inverse() * bind[root2]).to_scale_rotation_translation();
            if size.is_finite() && a1.is_finite() && at.is_finite()  {
                self.parents[root2] = Some(anchr);
                self.rest[root2] = Local { at, turn: a1, size: size.x };
            }
        }
        self.sort();
    }

    pub fn plcd(&self, pose: &[Local]) -> Vec<Mat4> {
        let mut outx = vec![Mat4::IDENTITY; pose.len()];
        for &i in &self.order {
            let own = pose[i].mtx();
            outx[i] = self.parents[i].map_or(own, |p| outx[p] * own);
        }
        outx
    }

    pub fn pose(&self, moment: Option<(&Motion, f32)>) -> Vec<Mat4> {
        let mut ps2 = self.rest.clone();
        if let Some((mot, time)) = moment {
            for (bn1, t) in mot.bones.iter().zip(mot.clip.pose(time)) {
                let Some(bn1) = bn1.and_then(|b| ps2.get_mut(b)) else { continue };
                *bn1 = if mot.clip.additive { Local { at: bn1.at + t.at, turn: bn1.turn * t.turn, size: bn1.size } } else { t };
            }
        }
        let plcd = self.plcd(&ps2);
        self.slots.iter().map(|(bn1, inver)| bn1.map_or(Mat4::IDENTITY, |b| plcd[b] * *inver)).collect()
    }

    pub fn bnds(&self, slots: &[Mat4]) -> (Vec3, Vec3) {

        let place = |v: &Vertex| -> Vec3 {
            let pullsx = v.slots.iter().zip(v.weights);
            pullsx.map(|(slot, weight)| slots[usize::from(*slot)].transform_point3(v.at) * (f32::from(weight) / 255.0)).sum()
        };
        let po: Vec<Vec3> = self.points.iter().map(place).filter(|at| at.is_finite()).collect();
        let bb = |mut of: Vec<f32>, bb: f32| {
            of.sort_unstable_by(f32::total_cmp);
            of.get((of.len() as f32 * bb) as usize).copied().unwrap_or(0.0)
        };
        let mddl = Vec3::from_array(std::array::from_fn(|i| bb(po.iter().map(|at| at[i]).collect(), 0.5)));
        let most_val = bb(po.iter().map(|at| at.distance(mddl)).collect(), 0.75) * 3.0;
        let nr = po.iter().filter(|at| at.distance(mddl) <=  most_val);
        nr.fold(None, |found, at| Some(found.map_or((*at, *at), |(lo, hgh): (Vec3, Vec3)| (lo.min(*at), hgh.max(*at)))))
            .unwrap_or((Vec3::splat(-1.0), Vec3::ONE))
    }

    pub fn pnt(&mut self, files: &Files, names:   &[String]) {
        let mut known: HashMap<String, Option<usize>> = HashMap::new();
        let mut pxls = 0;
        for y in names {
            let mut mat = Material { picture: None, tint: Vec3::ONE, blend: Blend::Solid };
            let stuff = files.get3(&cmpld(y)).and_then(|ff| Resource::new(&ff)?.vals(b"DATA"));
            let Ok(stuff) = stuff else {
                self.missing += 1;
                self.shape.materials.push(mat);
                continue;
            };
            let fnd =  |lst: &str, names: &[&str]| {
                let lst = stuff.get(lst).list();
                names.iter().find_map(|y| lst.iter().find(|v| v.get("m_name").txt1().eq_ignore_ascii_case(y)))
            };
            let on = |y: &str| fnd("m_intParams", &[y]).is_some_and(|v| v.get("m_nValue").int() != 0);
            mat.blend = if on("F_ADDITIVE_BLEND") {
                Blend::Glow
            } else if on("F_TRANSLUCENT") || on("F_GLASS") {
                Blend::Glass
            } else if on("F_ALPHA_TEST")  {
                Blend::Holes
            } else {
                Blend::Solid
            };
            if let Some(a_tint) = fnd("m_vectorParams", &["g_vColorTint", "g_vColorTint1"]) {
                 let a_tint = a_tint.get("m_value").vec3();
                 if a_tint.is_finite() {
                    mat.tint = a_tint.clamp(Vec3::ZERO, Vec3::splat(4.0)).powf(2.2);
                }
            }
            let pctr = |names: &[&str]| fnd("m_textureParams", names).map(|p| cmpld(p.get("m_pValue").txt1()));
            let read = |y: &str| files.get3(y).and_then(|ff| texture::get3(&ff));
            let mut thing = None;
            if mat.tint != Vec3::ONE
                && fnd("m_intParams", &["g_bMaskColorTint1"]).is_none_or(|v| v.get("m_nValue").int() != 0)
                && let Some(y) = pctr(&["g_tTintMaskRimLightMask", "g_tTintMask"])
            {
                thing = read(&y).ok().map(|thing| (y.clone(), thing, mat.tint));
                if thing.is_some() || !y.contains("/default_mask") {
                    mat.tint   = Vec3::ONE;
                }
            }
            if let Some(y) = pctr(&["g_tColor", "g_tColor1", "g_tColorA", "g_tAlbedo", "g_tBaseColor"]) {
                let key = thing.as_ref().map_or(y.clone(), |(thing,   _, a_tint)| format!("{y} {thing} {a_tint}"));
                mat.picture = *known.entry(key).or_insert_with(|| {
                    let pctr = read(&y).ok().filter(|p| pxls + p.pixels.len() <= MAX_PIXELS);
                    self.missing += usize::from(pctr.is_none());
                    let mut pctr = pctr?;
                    pxls += pctr.pixels.len();
                    if let Some((_, thing, a_tint)) = &thing {
                        pctr.tint(thing,  *a_tint);
                    }
                    self.shape.pictures.push(pctr);
                    Some(self.shape.pictures.len() - 1)
                });
            }
            self.shape.materials.push(mat);
        }
    }
}
