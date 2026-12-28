use super::*;

impl App {
    pub fn goto(&mut self, s: Server) {
        let reque = self.next();
        let going = Going {
            request: reque,
            server: s,
            password: String::new(),
            needs: None,
            getting: None,
            failed: None,
            others: Vec::new(),
        };
        self.asksrv(&going);

        self.dialog = Some(Dialog::Server(Box::new(going)));
    }

    pub fn asksrv(&self, going:  &Going) {
        let (r, addrss, gm) = (going.request,   going.server.address.clone(),  self.game.clone());
        let unknwn = going.server.most == 0;
        self.spawn(move || {
            Msg::Needs(r, gm.and_then(|gm| super::super::ans1(servers::nds2(&gm, &addrss, unknwn))).map(Box::new))
        });

    }

    pub fn going(&mut self, r: u64) -> Option<Box<Going>> {
        match self.dialog.take() {
            Some(Dialog::Server(going)) if going.request == r => Some(going),
            other => {
                self.dialog = other;
                None
            }
        }
    }

    pub fn ndsgot(&mut self, requ_x: u64, nd: Answer<Box<Needs>>) {
        let Some(mut gng) = self.going(requ_x) else { return };
        if let Ok(Some(about)) = nd.as_ref().map(|n| n.about.clone())
            && !about.name.is_empty()
        {
            if super::super::ndsfallb(&about.name) {
                self.fntwant();
            }
            gng.server = about;
        }
        let pln2 = nd.as_ref().is_ok_and(|n| n.files.is_empty() && n.other_maps.is_empty()) && !gng.server.locked;
        gng.needs = Some(nd.map(|n| *n));
        if pln2 {
            self.get1(&mut gng, false);
        }
        self.dialog =   Some(Dialog::Server(gng));
    }

    pub fn get1(&mut self, going: &mut Going, an: bool) {
        let (Some(Ok(needs_2)), Ok(game_x)) = (going.needs.clone(), self.game.clone()) else { return };
        let progress2 = Arc::new(Progress::default());
        going.getting = Some(progress2.clone());
        (going.failed,  going.others) = (None, Vec::new());
        let (rq, ctx) = (going.request,  self.ctx.clone());
        self.spawn(move || {
            let wake = || ctx.request_repaint_after(Duration::from_millis(100));
            Msg::Fetched(rq, super::super::ans1(servers::ftch(&game_x, &needs_2, an, &progress2, &wake)))
        });
    }

    pub fn files_got(&mut self, foo: u64, x: Answer<Vec<String>>) {
        let Some(mut gng) = self.going(foo) else { return };
        gng.getting = None;
        match x {
            Ok(othrs) if othrs.is_empty() => return self.join(&gng),
            Ok(othrs) => gng.others = othrs,
            Err(e)  => gng.failed = Some(e),
        }
        self.dialog = Some(Dialog::Server(gng));
    }

    pub fn join(&mut self, gng: &Going) {
        let Some(Ok(need)) = &gng.needs else { return };
        let j =   Join { address: need.address.to_string(), password: gng.password.clone(), log: 0 };
        self.start_w(move |s| crate::launch::join(s, j));
    }
}
