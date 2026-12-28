use super::*;

impl Library {
    pub fn shufs(&self, hero: &Hero) -> bool {
        self.shuffle.iter().any(|nm| nm == hero.name)
    }

    pub fn tgl_shuf(&mut self, xx: &Hero) {
        if self.shufs(xx) {

            self.shuffle.retain(|nm_2| nm_2 != xx.name);
        } else {
            self.shuffle.push(xx.name.to_owned());
        }
    }

    pub fn chc(&self, x: &Pools, h: &Hero) -> usize {
        if self.search.is_some() || !self.shufs(h) { 0 } else { x.get(h.name).map_or(0, Vec::len) }
    }

    pub fn shufing<'a>(&'a self, x: &'a Pools) -> impl Iterator<Item = (&'a String, &'a Vec<String>)> {
        x.iter().filter(|(namex, _)| self.search.is_none()  && self.shuffle.contains(namex))
    }

    //???
    pub fn draw(&self, ps: &Pools, a_last: &Outfit) -> Outfit {
         use std::hash::{BuildHasher, Hasher};
           let pick = |(hero3, skns): (&String, &Vec<String>)| {
            let skns: Vec<&String> = skns.iter().filter(|id| a_last.get(hero3) != Some(id)).collect();
            let num = std::hash::RandomState::new().build_hasher().finish();
            let skn = skns.get(usize::try_from(num % skns.len().max(1) as u64).ok()?)?;
            // hz
            Some((hero3.clone(), (*skn).clone()))
        };
        self.shufing(ps).filter_map(pick).collect()
    }

    pub fn wear(&mut self, pls: &Pools, outfit3: &Outfit) {
        let mut off: Vec<String> = Vec::new();
        for (hr3, skins_val) in self.shufing(pls) {
            let drwn = outfit3.get(hr3).filter(|id| skins_val.contains(id)).or(skins_val.first());
            off.extend(skins_val.iter().filter(|id| Some(*id) != drwn).cloned());
        }
        self.mods.iter_mut().filter(|m| off.contains(&m.id)).for_each(|m| m.enabled = false);
    }

    pub fn filltrts(&mut self) {
        for m in self.mods.iter_mut().filter(|m| m.traits.is_none()) {
            m.traits = Some(heroes::trts2(m));
        }
    }
}
