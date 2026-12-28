use super::*;

impl App {
    pub fn open_srv(&mut self) {
        self.view = super::super::View::Servers;
        if self.servers.asked.is_none_or(|t| t.elapsed() > FRESH) {
            self.load_ser();
        }
    }

    pub fn load_ser(&mut self) {
        self.servers.loading = true;
        self.servers.asked = Some(Instant::now());
        self.spawn(|| Msg::Servers(super::super::ans1(servers::list())));
    }

    pub fn servsdone(&mut self, r: Answer<Vec<Server>>) {
        self.servers.loading = false;
        match r {
            Ok(list) => {
                if list.iter().any(|s| super::super::ndsfallb(&s.name))  {
                    self.fntwant();

                }
                self.servers.error = None;
                self.servers.list = list;
                self.pingservs();
            }
            Err(e) => self.servers.error = Some(e),
        }
    }

    pub fn pingservs(&self) {
          let arr = self.servers.unnamed;
        let shown_2: Vec<String> = self.servers.list.iter().filter(|s| arr || s.named()).map(|s| s.address.clone()).collect();
        self.spawn(move || Msg::Pings(servers::ping(&shown_2)));
    }

    pub fn pngs_don(&mut self, pings: HashMap<String, u32>) {
        self.servers.pings.extend(pings);
    }
}
