use super::*;

pub enum Msg {
    Image(String, bool, bool, Option<super::images::ImagePair>),
    Installed { job: u64, replaces: Option<String>, result: Answer<Mod> },
    Page { request: u64, result: Answer<Page> },
    Categories   { kind: Kind, parent: Option<u64>,   result: Answer<Vec<gamebanana::Category>> },
    Details { request: u64, result: Answer<Details> },
    Presets(Answer<Vec<Preset>>),
    Crosshairs(Answer<Vec<crate::crosshair::Shared>>),
    Servers(Answer<Vec<crate::servers::Server>>),
    Pings(HashMap<String, u32>),
    Needs(u64, Answer<Box<crate::servers::Needs>>),
    Fetched(u64, Answer<Vec<String>>),
    Joined(Answer<bool>),
    Traits(Vec<(String, library::Traits)>),
    Updates(mods::Online),
    Conflicts(u64, HashMap<String, Vec<String>>, library::Pools, HashSet<String>, HashSet<String>),
    Shown(u64, Answer<Box<preview::Loaded>>),
    Clips(u64, Vec<preview::Clip>),
    Motion(u64, String, Answer<crate::model::Motion>),
    Looked(Option<crate::patch::Look>),
    List(u64, lists::Found),
    Dmm(u64, Answer<crate::dmm::Found>),
    Imported(u64, Answer<crate::dmm::Import>),
    Heard { number: u64, result: Answer<()> },
    Played(Answer<()>),
    Late(Option<String>),
    Running(bool),
    Front(String, mpsc::Sender<()>),
    Files(Vec<PathBuf>),
    GameFolder(PathBuf),
    Shared(Answer<usize>),
    Restored(Answer<()>),
    Font(Option<egui::FontData>),
    Clicked(lists::Clicked),
    Queued(Answer<Option<lists::Clicked>>),
    Member(u64, Answer<gamebanana::Member>),
    Links(bool, Answer<()>),
    UpdateChecked(Answer<Option<crate::update::Offer>>),
    UpdateDownloaded(Answer<PathBuf>),
    #[cfg(windows)]
    UpdateStarted(Answer<()>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {

        Home,
    Browse,
    Optimize,
    Crosshair,
    Servers,
    Settings,
}

pub struct Notice {
    pub text: String,
    pub error: bool,
    pub late: bool,
    pub since: Instant,
}

impl Notice {
    pub fn new(text: String, e: bool) -> Self {
        Self { text, error: e, late: false, since: Instant::now() }
    }

    pub fn lasts(&self) -> Duration {
        let r = Duration::from_millis(50 * self.text.chars().count() as u64);

        let time =  Duration::from_secs(5) + r;
        if self.error { (time * 2).min(Duration::from_secs(40)) } else {  time.min(Duration::from_secs(20)) }
    }
}

pub struct Job {
    pub id: u64,
    pub name: String,
    pub file: Option<(Kind, u64)>,
    pub item: Option<u64>,
    pub progress: Arc<net::Progress>,
    pub copies: bool,
}

pub enum Dialog {
    Files(String),
    Remove(String),
    Rename(String, String),
    Hero(String),
    Details(Box<browse::Open>),
    List(Box<lists::Pasted>),
    Profiles(profiles::Editing),
    Preview(Box<preview::Open>),
    Dmm(Box<dmm::Open>),
    Server(Box<servers::Going>),
    Pair(Box<gb::Asked>),
}
