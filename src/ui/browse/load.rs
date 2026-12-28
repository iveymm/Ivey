use super::*;

impl App {
    pub fn brws_opnd(&mut self) {
        if self.browse.page == 0 && !self.browse.loading {
            self.srch();
        }
        self.wantlsts();
    }

    pub fn wantlsts(&mut self) {
        let kind = self.browse.query.kind;
        self.want_cat(Kind::Mod, None);
        self.want_cat(kind, None);
        if self.browse.top.is_some() {
            self.want_cat(kind, self.browse.top);
        }
    }

    pub fn want_cat(&mut self, knd: Kind, p: Option<u64>) {
        if !self.browse.categories.contains_key(&(knd, p))  {
            self.spawn(move || Msg::Categories {


                kind: knd,
                parent: p,
                result: super::super::ans1(gamebanana::cats(knd, p)),
            });
        }
    }

    pub fn cats_in(&mut self, kind: Kind, pare: Option<u64>, resul2: Answer<Vec<Category>>) {
        if let Ok(zz) = resul2 {
            self.browse.categories.insert((kind, pare), zz);
        }
    }

    pub fn srch_for(&mut self, text: &str) {
        let stt1  = &mut self.browse;
        if stt1.page == 0 || stt1.query.text != text || stt1.query.category.is_some() || stt1.query.kind != Kind::Mod {
            stt1.text = text.to_owned();
            stt1.query.kind = Kind::Mod;
            (stt1.top, stt1.sub) = (None, None);
            self.srch();
        }
        self.wantlsts();
    }

    pub fn findsks(&mut self, hr: &Hero) {
        self.view = super::super::View::Browse;
        self.browse.text.clear();
        self.browse.query.kind =  Kind::Mod;
        (self.browse.top, self.browse.sub) = (Some(SKINS), Some(hr.category));


        self.srch();
        self.wantlsts();
    }

    pub fn srch(&mut self) {
        let state = &mut self.browse;
        state.typed = None;
        state.query.category  = state.sub.or(state.top);
        state.query.text = state.text.trim().to_owned();
        state.items.clear();
        state.searches += 1;
        state.page = 0;
        state.last = false;
         state.total = 0;
        self.images.trim();
        self.load_page();
    }

    pub fn load_page(&mut self) {
        let request3 = self.next();
        self.browse.request = request3;
        self.browse.loading = true;
        self.browse.error = None;
        let (query_2, page) = (self.browse.query.clone(), self.browse.page + 1);


        self.spawn(move || Msg::Page { request: request3, result: super::super::ans1(gamebanana::brws(&query_2, page)) });
    }

    pub fn pgdone(&mut self, request: u64, qq: Answer<Page>) {
        let stt = &mut self.browse;
        if request != stt.request {
            return;
        }
         stt.loading = false;
        match qq {
            Ok(pg) => {
                stt.page += 1;
                stt.total = pg.total;
                stt.last = pg.last;
                let nw: Vec<Item> = pg.items.into_iter().filter(|n| stt.items.iter().all(|i| i.id != n.id)).collect();
                let foreign = nw.iter().any(|i| ndsfallb(&i.name));
                stt.items.extend(nw);
                if foreign {
                    self.fntwant();
                }
            }
            Err(e) => stt.error = Some(e),
        }
    }
}
