use super::*;

impl Library {
    pub fn go_find(&mut self) {
           let bef = self.on();
        let mut search = Search { suspects: bef.clone(), before: bef, ..Search::default() };
        search.next();
        self.search = Some(search);
        self.set1find();
    }

    pub fn ans_find(&mut self, there: bool) {
        if let Some(s) = &mut self.search {
            if there {
                s.suspects.clone_from(&s.testing);
                s.seen = true;
            } else {
                s.gone = true;
                s.suspects.retain(|id| !s.testing.contains(id));
            }
            s.next();
        }
        self.set1find();
    }

    pub fn end_src(&mut self, blame: Option<&str>) {
        if let Some(mut srch2) = self.search.take() {
            srch2.before.retain(|id| Some(id.as_str()) != blame);
            self.turn_on(&srch2.before);
        }
    }

    pub fn set1find(&mut self) {
        if let Some(srch) = &self.search {
            let thing = srch.testing.clone();
            self.turn_on(&thing);
        }
    }
}
