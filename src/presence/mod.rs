mod log;
use crate::discord::Discord;
use crate::heroes::{self, Hero};
use crate::steam::{self, Game};
use crate::store::{self, Settings, now};
use anyhow::Result;
pub use log::*;
use serde_json::{Value, json};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

pub const LOG_OPTION: &str = "-condebug";
const LOOK_BACK: u64 = 8 * 1024 * 1024;
const PIECE: u64 = 4 * 1024 * 1024;

const LONGEST_LINE: usize = 64 * 1024;
const BETWEEN: Duration =  Duration::from_secs(4);
const REPEAT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Phase {
    #[default]
    Started,
    Menu,
    Hideout,
    Queue,
    Match,
    Over,
    Watching,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    phase: Phase,
    since: Option<u64>,
    hero: Option<&'static Hero>,
    party: u32,
    bots: bool,
    sandbox: bool,
    map: String,
}

const MOST_IN_PARTY: u32 = 6;

fn aftr1<'a>(line2: &'a str, strt: &str, ends: &[char]) -> Option<&'a str> {
    let zz = line2.split_once(strt)?.1.trim_start();
    Some(zz.split(ends).next().unwrap_or(zz)).filter(|word| !word.is_empty())
}

impl State {
    fn go(&mut self, xx: Phase, at: Option<u64>) {
        if self.phase != xx {
            (self.phase, self.since) = (xx, at);
        }
    }

    fn begmatch(&mut self) {
        if matches!(self.phase, Phase::Started | Phase::Menu | Phase::Hideout | Phase::Queue | Phase::Over) {
            self.go(Phase::Match, None);
            (self.hero, self.bots, self.sandbox) = (None, false, false);
        }
    }

    fn get3(&mut self, l: &str, at: Option<u64>) {
        const SPACE: &[char] = &[' ',  '\t'];
        let in_match = self.phase == Phase::Match;
        let hideou = self.map == "dl_hideout";
        if l.contains("Dispatching EventAppShutdown_t") || l.contains("Source2Shutdown")  {
            *self = Self::default();
        } else if let Some(map) = aftr1(l, "[Client] Map:", SPACE).or(aftr1(l, "[Client] Created physics for", SPACE))   {
            self.enter(map.trim_matches('"'),  at);
        } else if l.contains("Send msg 9010 ") {
            if matches!(self.phase, Phase::Started | Phase::Menu | Phase::Hideout) {
                self.go(Phase::Queue, at);
            }
        } else if l.contains("Send msg 9012 ") || l.contains(" msg 9014 ") {
            if self.phase == Phase::Queue {
                self.go(Phase::Hideout, at);
            }
        } else if l.contains("Lobby ") && l.contains(" for Match ") {
             if l.contains(" created") {
                self.begmatch();
            } else if l.contains(" destroyed") && in_match {
                self.go(Phase::Over, at);
            }
        } else if l.contains("Playing Broadcast") {
            self.go(Phase::Watching, at);
            self.map.clear();
        } else if let Some(serv) = aftr1(l, "Connected to '", &['\'']) {
            if l.contains("[Client]") && !serv.contains("loopback") && !serv.starts_with("127.") {
                self.begmatch();
                if self.since.is_none() {
                    self.hero = None;
                }
            }
        } else if let Some(w) = aftr1(l, "Disconnecting from server:", SPACE) {
            if w.contains("EXITING") {
                *self = Self::default();
            } else if !w.contains("LOOPDEACTIVATE") && (in_match || self.phase == Phase::Watching) {
                self.go(Phase::Over, at);
            }
        } else if let Some(mode) = aftr1(l, "LoopMode:", SPACE) {
            if mode == "menu"  && (in_match || self.phase == Phase::Watching) {
                self.go(Phase::Over, at);
            } else if mode == "menu" && self.phase == Phase::Started {
                self.go(Phase::Menu, at);
            }
        } else if l.contains("GameStateChanged:") || l.contains("ChangeGameState:") {
            let numbe = l.rsplit_once('(').and_then(|(_, n)| n.split(')').next()?.parse::<u32>().ok());
            match numbe {
                Some(7) if in_match && !hideou && self.since.is_none() => self.since = at,
                Some(8..=11) if in_match && !hideou => self.go(Phase::Over, at),
                _ => {}
            }
        } else if l.contains("Hideout Lobby Connection State:") {


            if l.contains("(0)") && self.phase == Phase::Hideout {
                self.party = 1;
            }
        } else if l.contains("Initializing bot for player slot") {
            self.bots |= in_match && !hideou; //???
        } else if let Some(tail1) = l.split_once("models/heroes").filter(|_| l.contains("Camera Pose Success"))   {
            self.playas(tail1.1.split('/').nth(1));
        } else if let Some(name_val) = aftr1(l, "[Server] Loaded hero", SPACE) {
            if !in_match || self.sandbox {
                self.playas(name_val.split('/').nth(1));
            }
        } else if let Some(count) = aftr1(l, "[Client] Players:", SPACE) {
            let bts = aftr1(l, "(", SPACE).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
            match count.parse::<u32>() {
                Ok(count) if hideou && !in_match => self.party  = self.party.max(count.clamp(1, MOST_IN_PARTY)),
                Ok(_) if in_match && bts > 1 => self.bots = true,
                _ => {}
            }
        } else if l.contains("CMsgGCToClientPartyEvent") {
            if l.contains("MatchMakingStopped") {
                if self.phase == Phase::Queue {
                    self.go(Phase::Hideout, at);
                }
            } else if l.contains("k_eJoinedParty") {
                self.party = (self.party.max(1) + 1).min(MOST_IN_PARTY);
            } else if ["LeftParty", "RemovedFromParty", "KickedFromParty", "PlayerKicked"].iter().any(|event| l.contains(event)) {
                self.party = self.party.saturating_sub(1).max(1);
            } else if l.to_ascii_lowercase().contains("disband") {
                self.party = 1;
            }
        }
    }

    fn enter(&mut self, map: &str, at: Option<u64>) {
        let map = map.rsplit('/').next().unwrap_or(map).trim_end_matches(".vpk").to_ascii_lowercase();
        if self.phase == Phase::Watching || map.is_empty() || map == "<empty>" {
            return;
        }
        match map.as_str() {
            "dl_hideout" => {
                if self.phase != Phase::Queue {
                    self.go(Phase::Hideout, at);
                }
            }
               "new_player_basics" => {
                self.begmatch();
                self.sandbox = true;
            }
            map if map.starts_with("dl_") || map.starts_with("street_") => self.begmatch(),
            _ => {}
        }
        self.map = map;
    }

    fn playas(&mut self, nme: Option<&str>) {
        let fr = match self.phase {
            Phase::Match => self.hero.is_none() || self.sandbox,
            Phase::Hideout | Phase::Queue => true,
            _ => false,
        };
        if fr && let Some(hero) = nme.and_then(heroes::bycode) {
            self.hero = Some(hero);
        }
    }

    fn actv(&self, strtd: u64) -> Value {
          let mut ot = json!({});
        if self.phase != Phase::Match || self.since.is_some() {
            ot["timestamps"] = json!({ "start": self.since.unwrap_or(strtd) });
        }
            let details = match self.phase {
            Phase::Started => None,
            Phase::Menu => Some(tr!("In the main menu")),
            Phase::Hideout => Some(tr!("In the hideout")),
            Phase::Queue => Some(tr!("Looking for a match")),
            Phase::Match if self.sandbox => Some(tr!("In the sandbox")),
            Phase::Match if self.bots => Some(tr!("In a match against bots")),
            Phase::Match => Some(tr!("In a match")),
            Phase::Over  => Some(tr!("After a match")),
            Phase::Watching => Some(tr!("Watching a match")),
        };
        if let Some(details) = details {
            ot["details"] = details.into();
        }
        let aln = matches!(self.phase, Phase::Started | Phase::Menu | Phase::Watching);
        if let Some(hero) = self.hero.filter(|_| !aln) {
            ot["assets"] = json!({ "large_image": hero.card(), "large_text": hero.name });
            if self.phase == Phase::Match {
                ot["state"] = tr!("Playing as {0}", hero.name).into();
            }
        }
        if self.party > 1 && !aln {
            if ot.get("state").is_none() {
                ot["state"] = tr!("In a party").into();
            }
            ot["party"] = json!({ "size": [self.party, MOST_IN_PARTY] });
        }
        ot
    }
}
