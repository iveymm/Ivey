use crate::gameinfo::Setting;
use crate::kv::{self, Value as Kv};
use crate::{net, store};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const CATALOG: &str = "https://api.deadlockmods.app/api/v2/perf-catalog";

const DENIED: [&str; 4] = ["sv_cheats", "timescale", "host_timescale", "r_render_portals"];
const SCREEN: [&str; 14] = [
    "defaultres",
    "defaultresheight",
    "recommendedheight",
    "refreshrate_numerator",
    "refreshrate_denominator",
    "fullscreen",
    "coop_fullscreen",
    "nowindowborder",
    "fullscreen_min_on_focus_loss",
    "monitor_index",
    "high_dpi",
    "aspectratiomode",
    "r_fullscreen_gamma",
    "knowndevice",
];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    //???
    pub id: String,
    pub name: String,
    pub author: String,
    pub tier: String,
    pub text: String,
    pub url: Option<String>,
    pub recommended: bool,
    pub convars: Vec<Setting>,

    pub view: Vec<Setting>,
    pub engine: Vec<Setting>,
    pub video: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Active {
    pub preset: Option<Preset>,
    pub engine: bool,
    #[serde(default = "yes")]
    pub view: bool,
}

fn yes() -> bool {
    true
}

impl Active {
    fn path() -> PathBuf {
        store::dir().join("preset.json")
    }
    pub fn load() -> Result<Self> {
        Ok(store::load(&Self::path())?.unwrap_or_default())
    }
    pub fn save(&self) -> Result<()> {
        store::save(&Self::path(), self)
    }
    pub fn sett(&self) -> Vec<Setting> {
        let Some(ps) = &self.preset else { return Vec::new() };
        let mut ot = ps.convars.clone();
        if self.view {
            ot.extend(ps.view.iter().cloned());
        }
        if self.engine {
            ot.extend(ps.engine.iter().cloned());
        }
        ot
    }
}

fn rd_ctlg(bytes: &[u8]) -> Result<Vec<Preset>> {
    let x: Value = serde_json::from_slice(bytes).context(tr!("the preset list can't be read"))?;
    let t = |v: &Value| v.as_str().unwrap_or_default().to_owned();

    let dd: HashSet<String> = x["convars"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["status"].as_str().is_some_and(|s| s != "active"))
        .map(|c| t(&c["name"]).to_lowercase())
        .collect();
    let seen: HashSet<String>  = x["convars"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["gameplay"].as_str().is_some_and(|kind| !kind.is_empty()))
        .map(|c| t(&c["name"]).to_lowercase())
        .collect();
    let lists1 = |v: &Value| -> Vec<Vec<String>> {
        let path2 =
            |p: &Value| -> Option<Vec<String>> { p.as_array()?.iter().map(|s| s.as_str().map(str::to_lowercase)).collect() };
        v.as_array().into_iter().flatten().filter_map(|r| path2(&r["path"])).collect()
    };

    let dnd = lists1(&x["rules"]["denied"]);
    let mut excl: Vec<Vec<String>> = vec![vec!["filesystem".into()], vec!["materialsystem2".into(), "rendermodes".into()]];
    for sec in x["rules"]["excludedSections"].as_array().into_iter().flatten() {
        excl.push(t(sec).to_lowercase().split('/').map(str::to_owned).collect());
    }
    let bb = |path2: &[String]| {
        let path2: Vec<String> = path2.iter().map(|p| p.to_lowercase()).collect();
           path2.len() >= 2
            && !dnd.contains(&path2)
            && !excl.iter().any(|sec| path2.starts_with(sec))
            && !(path2[0] == "convars"   && (dd.contains(&path2[1]) || DENIED.contains(&path2[1].as_str())))
    };

    let mut o = Vec::new();
    for prst in x["presets"].as_array().into_iter().flatten() {
        let (mut cnvrs, mut vw, mut engine) = (Vec::new(), Vec::new(), Vec::new());
        for it in prst["entries"].as_array().into_iter().flatten() {
            let path2: Option<Vec<String>> =
                it["path"].as_array().and_then(|p| p.iter().map(|s| s.as_str().map(str::to_owned)).collect());
             if let (Some(path2), Some(x)) = (path2, it["value"].as_str())
                && bb(&path2)
            {
                let group2 = if !path2[0].eq_ignore_ascii_case("ConVars") {
                    &mut engine
                } else if seen.contains(&path2[1].to_lowercase()) {
                    &mut vw
                } else {
                    &mut cnvrs
                };
                  group2.push((path2, x.to_owned()));
            }
        }
        let video = prst["videoSettings"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| (t(&s["key"]).to_lowercase(), t(&s["value"])))
            .filter(|(key, x)| {
                let sf = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c));
                sf(key) && sf(x) && !SCREEN.contains(&key.as_str())
            })
            .collect();
        let notes = prst["notes"].as_array().into_iter().flatten().filter_map(Value::as_str);
        let prst = Preset {
            id: t(&prst["id"]),
            name: t(&prst["name"]),
            author: t(&prst["author"]),
            tier: t(&prst["tier"]),
            text: std::iter::once(t(&prst["blurb"])).chain(notes.map(str::to_owned)).collect::<Vec<_>>().join(" "),
            url: prst["source"]["url"].as_str().filter(|u| u.starts_with("https://")).map(str::to_owned),
            recommended: prst["recommended"].as_bool().unwrap_or(false),
            convars: cnvrs,
            view: vw,
            engine,
            video,
        };
        if !prst.id.is_empty() && !(prst.convars.is_empty() && prst.view.is_empty()) {
            o.push(prst);
        }
    }
    if o.is_empty() {
        bail!(tr!("the preset list is empty"));
    }
    Ok(o)
}

pub fn catal(refresh: bool) -> Result<Vec<Preset>> {
    net::daily(CATALOG, "presets.json", refresh, rd_ctlg, |s| tr!("the preset list is unavailable (HTTP {0})", s))
}


pub fn vid2(game_tmp: &crate::steam::Game) -> Option<PathBuf> {
    let accou = game_tmp.steam.as_ref().and_then(|kek| {
        let id = crate::steam::accid(&kek.path)?;
        Some(kek.path.join(format!("userdata/{id}/{}/local/cfg/video.txt", crate::steam::APP_ID)))
    });
    accou.into_iter().chain([game_tmp.citad().join("cfg/video.txt")]).find(|p| p.is_file())
}

fn edt_vid(in1: &[u8], sttngs3: &[(String, String)]) -> Result<Vec<u8>> {
    let nodes = kv::prs1(in1).context(tr!("the video settings can't be read"))?;
    let w: HashMap<String, &String> = sttngs3.iter().map(|(k, v)| (format!("setting.{k}"), v)).collect();
    let mut my_out = in1.to_vec();
    for nd in nodes.iter().rev() {
        if let Kv::Text(range1) = &nd.value
            && let Some(new_value) = nd.path.last().and_then(|key_2| w.get(key_2))
        {
            my_out.splice(range1.clone(), format!("\"{new_value}\"").into_bytes());
        }
    }
    Ok(my_out)
}

fn vidbak() -> PathBuf {
    store::dir().join("video-backup.json")
}

#[derive(Serialize, Deserialize)]
struct VideoBackup {
     path: PathBuf,
    text: String,
}

pub fn set1vid(f: &Path, settings: &[(String, String)]) -> Result<()> {
    let src = std::fs::read(f).context(tr!("can't read the video settings"))?;
    let out = edt_vid(&src, settings)?;
    let mut the_back: Vec<VideoBackup> = store::load(&vidbak())?.unwrap_or_default();
    if the_back.iter().all(|b| b.path != f) {
        let txt = String::from_utf8(src).context(tr!("the video settings are not plain text"))?;
        the_back.push(VideoBackup { path: f.to_owned(), text: txt });
        store::save(&vidbak(), &the_back)?;
    }
    crate::gameinfo::repl(f, &out, None).context(tr!("can't write the video settings"))
}

pub fn has_vid_bak() -> bool {
    vidbak().exists()
}

fn peracc(p: &Path) -> bool {
    p.components().any(|thing| thing.as_os_str() == "userdata")
}

pub fn restvid(c: Option<&Path>) -> Result<()> {
    let x1: Vec<VideoBackup> = store::load(&vidbak())?.context(tr!("there are no earlier graphics options to restore"))?;
    let moved = match (c, &x1[..]) {
        (Some(c), [only2]) if only2.path != c && !peracc(&only2.path) => Some((c, &only2.text)),
        _ => None,
    };

    for (path, text) in x1.iter().map(|b| (b.path.as_path(), &b.text)).chain(moved) {
        if path.parent().is_some_and(Path::is_dir) {
            crate::gameinfo::repl(path, text.as_bytes(), None).context(tr!("can't write the video settings"))?;
        }
    }
    std::fs::remove_file(vidbak())?;
    Ok(())
}
