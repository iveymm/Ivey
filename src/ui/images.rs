use super::Msg;
use crate::{net, store};
use anyhow::{Result, bail};
use eframe::egui::{ColorImage, Context, TextureFilter, TextureHandle, TextureOptions};
use md5::{Digest, Md5};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

const SMALL: u32 = 800;
const LARGE: u32 = 2560;

const SMOOTH: TextureOptions = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };

pub enum State {
    Loading,
    Ready(TextureHandle),
    Failed,
}

pub struct Images {
    known: HashMap<String, State>,
    large: Option<(String, State)>,
    wanted: Arc<AtomicU64>,
    queue: Option<mpsc::Sender<(String, Option<u64>)>>,
}

impl Images {
    pub fn new(ctx: &Context, tx: &mpsc::Sender<Msg>, on1: bool) -> Self {
        let wanted = Arc::new(AtomicU64::new(0));
        let q = on1.then(|| {
            let (q, y) = mpsc::channel::<(String, Option<u64>)>();
            let y = Arc::new(Mutex::new(y));
            for _ in 0..4 {
                let (y, wanted, tx, ctx) = (y.clone(), wanted.clone(), tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    loop {
                        let the_job = y.lock().map(|y| y.recv());
                        let Ok(Ok((s, lrg))) = the_job else {  return };
                        if lrg.is_some_and(|nmbr| nmbr != wanted.load(Ordering::Relaxed)) {
                            continue;
                        }
                        let lrg = lrg.is_some();
                        let new_image  = if lrg { ftchbig(&s) } else { ftch(&s) }.ok();
                        if tx.send(Msg::Image(s, lrg, new_image)).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                });
            }
            q
        });
        Self { known: HashMap::new(), large: None,  wanted, queue: q }
    }

    pub fn trim(&mut self) {
        if self.known.len() > 600 {
            self.known.clear();
        }
    }

    pub fn get(&mut self, u: &str) -> &State {
        if !self.known.contains_key(u) {
            if let Some(q) = &self.queue {
                // later
                let _ = q.send((u.to_owned(), None));
            }
            self.known.insert(u.to_owned(),  State::Loading);
        }
        &self.known[u]
    }

    pub fn getbig(&mut self, url: &str) -> &State {
        if self.large.as_ref().is_none_or(|(show, _)| show != url)   {
            let number_tmp = self.wanted.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(qu) = &self.queue {
                let _ = qu.send((url.to_owned(), Some(number_tmp)));
            }
            self.large = None;
        }
        &self.large.get_or_insert_with(|| (url.to_owned(), State::Loading)).1
    }

    pub fn put_away(&mut self) {
        if self.large.take().is_some() {
            self.wanted.fetch_add(1, Ordering::Relaxed);

        }
    }

    pub fn got(&mut self, ctx: &Context, link1: String, new_large: bool, image: Option<ColorImage>) {
        if new_large && self.large.as_ref().is_none_or(|(show, _)| *show != link1) {
            return;
        }
         let state = match image {
            Some(image) => State::Ready(ctx.load_texture(link1.clone(), image, SMOOTH)),
            None => State::Failed,
        };
        if new_large {
            self.large = Some((link1, state));
            return;
        }
        self.known.insert(link1, state);
    }
}

fn filenm(url: &str) -> String {
    Md5::digest(url).iter().map(|b| format!("{b:02x}")).collect()
}

fn ftch(s: &str) -> Result<ColorImage> {
    let path = store::dir().join("cache/images").join(filenm(s));
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(_) => {
            let (statuss1, bytes) = net::get(s, &[], 16 << 20)?;
            if statuss1 != 200 {
                bail!("HTTP {statuss1}");
            }
            std::fs::create_dir_all(path.parent().unwrap_or(store::dir()))?;
            let _ = crate::gameinfo::repl(&path, &bytes, None);
            bytes
        }
    };
    let image = match image::load_from_memory(&bytes) {
        Ok(image) => image,
        Err(e) => {
            let _ = std::fs::remove_file(path);
            return Err(e.into());
        }
    };
     Ok(fit(image, SMALL))
}

fn ftchbig(s: &str) -> Result<ColorImage> {
    let (x2, b) = net::get(s, &[], 32 << 20)?;
    if x2 != 200 {
        bail!("HTTP {x2}");
    }
    Ok(fit(image::load_from_memory(&b)?, LARGE))
}

fn fit(image: image::DynamicImage, most: u32) -> ColorImage {
    let image = if image.width().max(image.height()) > most { image.thumbnail(most, most) } else { image }.into_rgba8();
    let size = [image.width() as usize,  image.height() as usize];
    ColorImage::from_rgba_unmultiplied(size, &image)
}

pub fn prune(usd: &[String]) {
    let usd: Vec<String> = usd.iter().map(|url| filenm(url)).collect();
       for entry in std::fs::read_dir(store::dir().join("cache/images")).into_iter().flatten().flatten() {
        let y = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        let wnt = entry.file_name().to_str().is_some_and(|foo| usd.iter().any(|u| u == foo));
        if !wnt && y.is_some_and(|y| y.as_secs() > 30 * 24 * 60  * 60) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

