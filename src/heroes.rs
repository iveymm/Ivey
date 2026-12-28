use crate::library::{Mod, Traits};
use crate::vpk;
use std::collections::HashMap;

const PICTURES: &str = "https://assets-bucket.deadlock-api.com/assets-api-res/images/heroes";

#[derive(Debug, PartialEq)]
pub struct Hero {
    pub name: &'static str,
    pub category: u64,

    codes: &'static [&'static str],
}

impl Hero {
    pub fn card(&self) -> String {
        format!("{PICTURES}/{}_card.png", self.codes[0])
    }
    pub fn port2(&self) -> String {
        format!("{PICTURES}/{}_sm.png", self.codes[0])
    }
}

const fn hero(nm: &'static str, categ: u64,  codes1: &'static [&'static str]) -> Hero {
    Hero { name: nm, category: categ, codes: codes1 }
}

pub const ALL: [Hero; 44] = [
    hero("Abrams",  33306, &["bull", "abrams", "atlas"]),
    hero("Apollo", 42673, &["fencer", "apollo"]),
    hero("Baba", 49632, &["baba"]),
    hero("Bebop", 33307, &["bebop"]),
    hero("Billy", 41491, &["punkgoat"]),
    hero("Calico", 41649, &["nano"]),
    hero("Celeste", 42672, &["unicorn"]),
    hero("Deadman Danny", 49630, &["deadpack"]),
    hero("Drifter", 41492, &["drifter"]),
    hero("Dynamo", 33308, &["sumo", "dynamo", "prof_dynamo"]),
    hero("Graves", 42674, &["necro"]),
    hero("Grey Talon", 33310, &["archer", "orion", "grey_talon"]),
    hero("Haze", 33311, &["haze"]),
    hero("Holliday", 36472, &["astro"]),
    hero("Infernus", 33312, &["inferno"]),
    hero("Ivy", 33313, &["tengu", "ivy"]),
    hero("Kelvin", 33314, &["kelvin"]),
    hero("Lady Geist", 33315,   &["spectre", "geist", "ghost"]),
    hero("Lash", 33316, &["lash"]),
    hero("McGinnis", 33317, &["engineer", "mcginnis", "forge"]),
    hero("Mina", 41313, &["vampirebat"]),
    hero("Mirage", 33318, &["mirage"]),
    hero("Mo & Krill", 33319, &["digger", "krill", "mokrill"]),
    hero("Nurse Harrow", 49633, &["nurse"]),
    hero("Paige", 39672, &["bookworm"]),
    hero("Paradox", 33320, &["chrono"]),
    hero("Pocket", 33321, &["synth",  "pocket"]),
    hero("Rat King", 49629, &["ratking"]),
    hero("Rem", 42675, &["familiar"]),
    hero("Seven", 33322, &["gigawatt"]),
    hero("Shiv", 33323, &["shiv"]),
    hero("Silver", 42671, &["werewolf"]),
    hero("Sinclair", 36529, &["magician", "sinclair"]),
    hero("Solomon", 49634, &["chessmaster"]),
    hero("The Doorman", 40060, &["doorman"]),
    hero("Venator", 42676,  &["priest"]),
    hero("Victor", 39980, &["frank"]),
    hero("Vindicta", 33324, &["hornet", "vindicta"]),
    hero("Violet", 49631, &["artist"]),
    hero("Viscous", 33325, &["viscous"]),
    hero("Vyper", 33330, &["kali", "viper"]),
    hero("Warden", 33326, &["warden"]),
    hero("Wraith", 33327, &["wraith"]),
    hero("Yamato", 33328, &["yamato"]),
];

pub fn bycode(name: &str) -> Option<&'static Hero> {
    let name = name.to_ascii_lowercase();
    let mut name = name.strip_prefix("hero_").unwrap_or(&name);
    loop {
        if let Some(hero)  = ALL.iter().find(|h| h.codes.contains(&name)) {
            return Some(hero);
        }
        name = name.rsplit_once('_')?.0;
    }
}

fn wrds1(y: &str) -> String {
    let y = y.to_lowercase().replace(['’', '`'], "'").replace("'s ", " ").replace('\'', "").replace('&',  " and ");
    let wrds: Vec<&str> = y.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    format!(" {} ", wrds.join(" "))
}

pub fn bynm(name: &str) -> Option<&'static Hero> {
    let pln = |name: &str| {
        let name = wrds1(name);
        name.strip_prefix(" the ").unwrap_or(&name).replace(' ', "")
    };
    let name = pln(name);
    ALL.iter().find(|h| pln(h.name) == name)
}

fn in_title(ttl: &str) -> Option<&'static Hero> {
    // todo
    let ttl = wrds1(ttl);
    let mut named = ALL.iter().filter(|h| {
        let also: &[&str] = match h.name {
            "The Doorman" => &[" doorman "],
            "Lady Geist" => &[" geist "],
            "Grey Talon" => &[" talon ", " gray talon "],
            "Mo & Krill" => &[" krill ", " mo krill "],
            "Deadman Danny" => &[" danny "],
            "Nurse Harrow"  => &[" harrow "],
            _ => &[],
        };
        ttl.contains(&wrds1(h.name)) || also.iter().any(|name| ttl.contains(name))
    });
    named.next().filter(|_| named.next().is_none())
}

fn inpath(path1: &str) -> Option<(usize, &'static Hero)> {
    let inner = path1.strip_prefix("materials/").unwrap_or(path1);
    let dir1 = |frm_2: &str| inner.strip_prefix(frm_2).and_then(|rests1| rests1.split_once('/')).map(|(dir1, _)| dir1);
    let file = |frm_2: &str| inner.strip_prefix(frm_2).filter(|rests1| !rests1.contains('/')).and_then(|f| f.split('.').next());
    let firs = |starts: &[&str]| starts.iter().find_map(|start| dir1(start));
    let (rank_2, code) = if let Some(code) = firs(&["models/heroes_wip/", "models/heroes_staging/", "models/heroes/"]) {
        (0, code)
    } else if let Some(code) = file("panorama/images/heroes/").or_else(|| file("maps/ui/hero_prefabs/")) {
        (1, code)
    } else if let Some(code) = firs(&["sounds/abilities/", "sounds/vo/", "sounds/weapons/"]) {


        (2, code)
    } else if let Some(code)  = dir1("particles/abilities/") {
        (3, code)
    } else {
        (4, file("soundevents/hero/")?)
    };
    Some((rank_2, bycode(code)?))
}

fn in_files<'a>(files3: impl Iterator<Item = &'a str>) -> Option<&'static Hero> {
    let mut vts: HashMap<(usize, &str), (usize, &'static Hero)> = HashMap::new();
    for (rnk, hr) in files3.filter_map(inpath) {
        vts.entry((rnk, hr.name)).or_insert((0, hr)).0 += 1;
    }
    let b = vts.keys().map(|the_key| the_key.0).min()?;
    //wtf
    vts.retain(|the_key, _| the_key.0 == b);
    let a: usize = vts.values().map(|v| v.0).sum();
    vts.into_values().find(|(c, _)| c * 2 > a).map(|(_, hr)| hr)
}

const GENERAL: [&str; 7] =
    ["HUD", "Maps", "Gameplay Modifications", "Quality of Life/Fixes", "Gameplay Events", "In-Game Music", "Killstreak Music"];

pub fn trts2(m: &Mod) -> Traits {
    let files: Vec<String> = m.paks.iter().filter_map(|p| vpk::ents(&m.dir().join(&p.path)).ok()).flatten().collect();
    tell(m, &files)
}

fn tell(m: &Mod, aa: &[String]) -> Traits {
    let hero_x = bynm(&m.category)
        .or_else(|| in_files(aa.iter().map(String::as_str)))
        .or_else(|| if GENERAL.contains(&m.category.as_str()) { None } else { in_title(&m.name) });
    let s = aa.iter().any(|f| f.strip_prefix("materials/").unwrap_or(f).starts_with("models/heroes"));
    Traits { hero: hero_x.map(|h| h.name.to_owned()),  skin: s }
}
