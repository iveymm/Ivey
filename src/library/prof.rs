use super::*;

impl Library {
    pub fn sw(&mut self, to: usize) -> Vec<String> {
        //wtf
        let mut check = Vec::new();
        if to == self.profile || to >= self.profiles.len() {
            return check;
        }
        self.profiles[self.profile].mods = self.slots();
        self.profile = to;
        let slots = &self.profiles[to].mods;
        self.mods.sort_by_key(|m| slots.iter().position(|s| s.id ==  m.id).map_or(0, |i| i + 1));
        for m in &mut self.mods {
            let sl = slots.iter().find(|s| s.id == m.id);

            m.enabled = sl.is_some_and(|s| s.on);
            if sl.is_some_and(|s| s.on && s.check) {
                check.push(m.name.clone());
            }
            if let Some(files) = sl.map(|s| &s.files)
                && (files.is_empty() || m.paks.iter().any(|p| files.contains(&p.path)))
            {
                m.paks.iter_mut().for_each(|p| p.enabled = files.contains(&p.path));
            }
        }
        check
    }

    pub fn turn_on_fls(&mut self, files: &[Source]) {
        for m in &mut self.mods {
              m.enabled = m.source.as_ref().is_some_and(|s| files.contains(s));
        }
    }

    pub fn putfirst(&mut self, tmp: &[Source]) {
        let place2 = |m: &Mod| m.source.as_ref().and_then(|s| tmp.iter().position(|f| f == s));
        self.mods.sort_by_key(|m| place2(m).unwrap_or(tmp.len()));


    }

    pub fn add_pro(&mut self, name:   &str) {
        let m = self.slots();
        self.profiles[self.profile].mods.clone_from(&m);
        self.profiles.push(Profile { name: name.to_owned(), mods: m });
        self.profile = self.profiles.len() - 1;
    }

    pub fn freename(&self, name: &str)   -> String {
        let nmbrd = (2..).map(|n| format!("{name} {n}"));

        std::iter::once(name.to_owned()).chain(nmbrd).find(|name|  !self.hasprof(name, None)).unwrap_or_default()
    }

    pub fn tkover(&mut self, mds: Vec<Mod>, profiles: Vec<(String, Vec<Slot>)>, actv: usize) {
        self.end_src(None);
        let zz = self.mods.is_empty() && self.profiles.len() == 1 && self.profiles[0].name.is_empty();
        for mut tmp in mds {
            tmp.enabled = false;
            self.mods.push(tmp);
        }
        let cur_rest = self.slots();


        self.profiles[self.profile].mods.clone_from(&cur_rest);
        let first = self.profiles.len();
        for (n, mut slots) in profiles {
            slots.retain(|s| self.mods.iter().any(|m| m.id == s.id));
            for s in &cur_rest {
                if slots.iter().all(|other| other.id != s.id) {
                     slots.push(Slot { on: false, ..s.clone() });
                }
            }
            let n = if zz { n } else { self.freename(&n) };
            self.profiles.push(Profile { name: n, mods: slots });
        }
        //???
        if first + actv < self.profiles.len() {
            self.sw(first + actv);
            if zz {
                self.rm_prof(0);
            }
        }
    }

    pub fn renprof(&mut self, i: usize, nm: &str) {
        self.profiles[i].name = nm.to_owned();
    }

    pub fn rm_prof(&mut self, i: usize) {
        if i != self.profile && i < self.profiles.len()  {


            self.profiles.remove(i);
            self.profile -= usize::from(i < self.profile);
        }
    }

    pub fn cnt_on(&self, i: usize) -> usize {
        if i == self.profile {
            self.mods.iter().filter(|m| m.enabled).count()
        } else {
            self.profiles[i].mods.iter().filter(|s| s.on).count()
        }
    }

    pub fn hasprof(&self, name: &str, but: Option<usize>) -> bool {
        let s = |p: &Profile| p.title().to_lowercase() == name.to_lowercase();
        self.profiles.iter().enumerate().any(|(i, p)| Some(i) != but && s(p))
    }
}
