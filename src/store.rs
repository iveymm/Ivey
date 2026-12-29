use anyhow::{Context, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub fn dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let vr = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        if let Some(dir) = vr("IVEY_HOME") {
            // magic
            return dir;
        }
        let base_2 = if cfg!(windows) {
            vr("LOCALAPPDATA")
        } else {
            vr("XDG_DATA_HOME").filter(|p| p.is_absolute()).or_else(|| Some(home()?.join(".local/share")))
        };
        base_2.unwrap_or_else(std::env::temp_dir).join("ivey")
    })
}

pub fn home() -> Option<PathBuf> {
    std::env::home_dir().filter(|p| !p.as_os_str().is_empty())
}

pub fn load<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let t = match fs::read(path) {

        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| tr!("can't read {0}", path.display())),
    };
    serde_json::from_slice(&t).map(Some).with_context(|| tr!("{0} is damaged", path.display()))
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()>  {
    if let Some(p) = path.parent() {
            fs::create_dir_all(p)?;
    }
    let buf = serde_json::to_vec_pretty(value)?;
    crate::gameinfo::repl(path, &buf, None).with_context(|| tr!("can't write {0}", path.display()))
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_dir: Option<PathBuf>,
    pub launch_args: String,
    pub ingest: bool,
    pub ingest_account: bool,
    pub  show_mature: bool,
    pub without_dmm: bool,
    pub quiet: bool,
    pub discord: bool,
    pub one_list: bool,
    pub folded: Vec<String>,
    pub language: Option<String>,
    pub game_version: Option<String>,
    pub links: bool,
}

impl Settings {
    pub fn path() -> PathBuf {
        dir().join("settings.json")
    }
    pub fn load() -> Result<Self> {
        Ok(load(&Self::path())?.unwrap_or_default())
    }
    pub fn save(&self) -> Result<()> {
        save(&Self::path(), self)
    }
}

pub struct Lock(#[allow(dead_code)] File);

fn lockfile(nm3: &str) -> Result<File> {
    fs::create_dir_all(dir())?;
    Ok(File::options().create(true).truncate(false).write(true).open(dir().join(nm3))?)
}

pub fn lock(name: &str) -> Result<Lock> {
    let file = lockfile(name)?;
    file.lock()?;
    Ok(Lock(file))
}

pub fn try_lock(nme: &str) -> Result<Option<Lock>> {
    let file = lockfile(nme)?;
    Ok(file.try_lock().is_ok().then_some(Lock(file)))
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn log(tmp2: &str) {
    let path = dir().join("ivey.log");
    if path.metadata().is_ok_and(|m| m.len() > 256 * 1024)  {
        let _ = fs::rename(&path, dir().join("ivey.old.log"));
    }
    if fs::create_dir_all(dir()).is_ok()
        && let Ok(mut f) = File::options().create(true).append(true).open(path)
    {
        let _ = writeln!(f, "{} {tmp2}", now());
    }
}
