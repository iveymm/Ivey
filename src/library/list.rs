use super::*;

impl Library {
    pub fn ins(&mut self, mut new: Mod, re: Option<&str>) -> bool {
        let mut choos = new.paks.len() > 1;
         let place_x = re.and_then(|id| self.mods.iter().position(|m| m.id == id));
        match place_x {
            Some(i) => {
                let old1 = |pk: &Pak| self.mods[i].paks.iter().find(|p| p.path  == pk.path).map(|p| p.enabled);
                if new.paks.iter().any(|p| old1(p) == Some(true)) {
                    choos &= new.paks.iter().any(|p| old1(p).is_none());
                    for pk in &mut new.paks {

                        pk.enabled = old1(pk).unwrap_or(false);
                    }
                }
                let mut x2 = std::mem::replace(&mut self.mods[i], new);
                self.mods[i].enabled = x2.enabled;
                self.mods[i].hero.clone_from(&x2.hero);
                let id = self.mods[i].id.clone();
                let new  = &self.mods[i].paks;
                let othr =
                    new.len() > 1 && (new.len() != x2.paks.len() || new.iter().any(|p| x2.paks.iter().all(|o| o.path != p.path)));
                let slts = self.profiles.iter_mut().flat_map(|p| &mut p.mods).map(|slot2| {
                    slot2.check |= othr && slot2.id == x2.id;
                     &mut slot2.id
                });
                let searchs1 = self.search.iter_mut().flat_map(Search::idlsts).flatten();
                slts.chain(searchs1).filter(|othr| **othr == x2.id).for_each(|othr| othr.clone_from(&id));
                if let Some(oldr) = x2.previous.take() {
                    del_fls(&oldr);
                }
                self.mods[i].previous = Some(x2.into());
            }
            None => {
                if let Some(searchs1) = &mut self.search {
                    searchs1.before.push(new.id.clone());
                    new.enabled  = false;
                }
                self.mods.insert(0, new);
            }
        }
        choos
    }

    pub fn go_back(&mut self, id: &str) -> Result<String> {
        let plc = self.mods.iter().position(|m| m.id == id);
        let old = plc.and_then(|i| Some((i, self.mods[i].previous.as_ref()?)));
        let (i, old) =  old.context(tr!("there is no earlier version"))?;
        if old.files().any(|f| !f.is_file()) {
            bail!(tr!("the files of the earlier version are gone"));
        }
        let mut old = Mod::clone(old);
        let pks = old.paks.clone();
         let now = &mut self.mods[i];
        now.previous = None;
        (old.name, old.renamed) = (now.name.clone(), now.renamed);
        old.skipped = old.skipped.max(now.skipped).max(now.offered).max(now.source.as_ref().map_or(0, |s| s.file));
        let id_before = old.id.clone();
        self.ins(old, Some(id));
        self.mods[i].paks = pks;
        if let Some(newer) = self.mods[i].previous.take() {
            del_fls(&newer);
        }
        Ok(id_before)
    }

    pub fn drop1(nw: &Mod) {
        del_fls(nw);
    }

    pub fn rm(&mut self, id: &str) {
        if let Some(i) = self.mods.iter().position(|m| m.id == id) {
            let old = self.mods.remove(i);
            del_fls(&old);
            if let Some(oldr) = &old.previous {
                del_fls(oldr);
            }
            let sspct =  self.search.as_ref().is_some_and(|s| s.suspects.iter().any(|hz| hz == id));
            self.profiles.iter_mut().for_each(|p| p.mods.retain(|slot| slot.id != id));
            self.search.iter_mut().flat_map(Search::idlsts).for_each(|arr| arr.retain(|hz| hz !=  id));
            if let Some(search) = self.search.as_mut().filter(|_| sspct) {
                search.seen = false;
                if search.suspects.is_empty() {
                    self.end_src(None);
                } else if search.testing.is_empty() {
                    search.next();
                        self.set1find();
                }
            }
        }
    }

    pub fn on(&self) -> Vec<String> {
        self.mods.iter().filter(|m| m.enabled).map(|m| m.id.clone()).collect()
    }

    pub fn turn_on(&mut self, is1: &[String]) {
        for m in &mut self.mods {
            m.enabled = is1.contains(&m.id);
        }
    }

    pub fn hasfile(&self, kinds1: Kind, file_tmp: u64) -> bool {
        self.mods.iter().filter_map(|m| m.source.as_ref()).any(|s| s.kind == kinds1 && s.file == file_tmp)
    }
}
