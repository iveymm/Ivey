mod cur;
mod get;
mod link;
use crate::net;
use anyhow::{Context, Result, bail};
pub use cur::*;
pub use get::*;
pub use link::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

const API: &str = "https://gamebanana.com/apiv11";

const DEADLOCK: &str = "20948";
pub const PER_PAGE: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default,  Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Mod,
    Sound,
}

impl Kind {
    fn api(self) -> &'static str {
        match self {
            Kind::Mod => "Mod",
            Kind::Sound => "Sound",
        }
    }

    pub fn page(self, id: u64) -> String {
        let sctn = if self == Kind::Mod { "mods" } else { "sounds" };

        format!("https://gamebanana.com/{sctn}/{id}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Downloads,
    Likes,
    Newest,
    Updated,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Downloads, Sort::Likes, Sort::Newest, Sort::Updated];

    pub fn lbl(self) -> &'static str {
        match self {
            Sort::Downloads => tr!("Most downloaded"),
            Sort::Likes => tr!("Most liked"),
            Sort::Newest => tr!("Newest"),
            Sort::Updated => tr!("Recently updated"),
        }
    }

    fn api(self) -> &'static str {
        match self {
            Sort::Downloads => "Generic_MostDownloaded",
            Sort::Likes => "Generic_MostLiked",
            Sort::Newest => "Generic_Newest",
            Sort::Updated => "Generic_LatestUpdated",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub kind: Kind,
    pub category: Option<u64>,
    pub sort: Sort,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct Item {
    pub kind: Kind,
    pub id: u64,
    pub name: String,
    pub author: String,
    pub category: String,
    pub thumb: Option<String>,
    pub audio: Option<String>,
    pub mature: bool,
    pub obsolete: bool,
    pub likes: u64,
    pub updated: u64,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub items: Vec<Item>,
    pub total: u64,
    pub last: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub children: bool,
}

pub fn catnm(s: &str) -> &str {
    match s {
        "Abilities" => tr!("Abilities"),
        "Animations" => tr!("Animations"),
        "Gameplay Events" => tr!("Gameplay Events"),
        "Gameplay Modifications" => tr!("Gameplay Modifications"),
        "HUD" => tr!("HUD"),
        "In-Game Music" => tr!("In-Game Music"),
        "Item Sounds"  => tr!("Item Sounds"),
        "Killsounds" => tr!("Killsounds"),
        "Killstreak Music" => tr!("Killstreak Music"),
        "Maps" => tr!("Maps"),
        "Model Replacement" => tr!("Model Replacement"),
        "Movement" => tr!("Movement"),
        "Other/Misc" => tr!("Other/Misc"),
        "Quality of Life/Fixes"  => tr!("Quality of Life/Fixes"),
        "Skins" => tr!("Skins"),
        "Sound Packs" => tr!("Sound Packs"),
        "VOs" => tr!("VOs"),
        "Weapons" => tr!("Weapons"),
        _ => s,
    }
}

#[derive(Debug, Clone, Default)]
pub struct Download {
    pub id: u64,
    pub name: String,
    pub size: u64,
    pub downloads: u64,
    pub url: String,
    pub md5: String,
    pub note: String,
    pub added: u64,
    pub flagged: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Details {
    pub item: Item,
    pub images: Vec<Picture>,
    pub short: String,
    pub text: String,
    pub downloads: u64,
    pub files: Vec<Download>,
}

