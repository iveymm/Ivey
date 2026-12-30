use super::Msg;
use crate::{net, store};
use anyhow::{Result, bail};
use eframe::egui::{ColorImage, Context, TextureFilter, TextureHandle, TextureOptions};
use md5::{Digest, Md5};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

const SMALL: u32 = 800;
const LARGE: u32 = 2560;
const MAX_BLUR_ATTEMPTS: u8 = 3;

const SMOOTH: TextureOptions = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };

pub enum State {
    Loading,
    Ready(TextureHandle, Option<TextureHandle>),
    Failed,
}

pub struct ImagePair {
    clear: ColorImage,
    blurred: Option<ColorImage>,
}

struct BlurRetry {
    attempts: u8,
    after: Instant,
}

pub struct Images {
    known: HashMap<String, State>,
    pending_blur: HashSet<String>,
    retry_blur: HashMap<(String, bool), BlurRetry>,
    large: Option<(String, State)>,
    large_blur_pending: bool,
    wanted: Arc<AtomicU64>,
    queue: Option<mpsc::Sender<(String, Option<u64>, bool)>>,
}

impl Images {
    pub fn new(ctx: &Context, tx: &mpsc::Sender<Msg>, on1: bool) -> Self {
        let wanted = Arc::new(AtomicU64::new(0));
        let q = on1.then(|| {
            let (q, y) = mpsc::channel::<(String, Option<u64>, bool)>();
            let y = Arc::new(Mutex::new(y));
            for _ in 0..4 {
                let (y, wanted, tx, ctx) = (y.clone(), wanted.clone(), tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    loop {
                        let the_job = y.lock().map(|y| y.recv());
                        let Ok(Ok((s, lrg, blur))) = the_job else {  return };
                        if lrg.is_some_and(|nmbr| nmbr != wanted.load(Ordering::Relaxed)) {
                            continue;
                        }
                        let lrg = lrg.is_some();
                        let new_image = if lrg { ftchbig(&s, blur) } else { ftch(&s, blur) }.ok();
                        if tx.send(Msg::Image(s, lrg, blur, new_image)).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                });
            }
            q
        });
        Self { known: HashMap::new(), pending_blur: HashSet::new(), retry_blur: HashMap::new(), large: None, large_blur_pending: false, wanted, queue: q }
    }

    pub fn trim(&mut self) {
        if self.known.len() > 600 {
            self.known.clear();
            self.pending_blur.clear();
            self.retry_blur.retain(|(_, large), _| *large);
        }
        if self.retry_blur.len() > 600 {
            self.retry_blur.clear();
        }
    }

    fn can_blur(&self, url: &str, large: bool) -> bool {
        self.retry_blur.get(&(url.to_owned(), large)).is_none_or(|retry| {
            retry.attempts < MAX_BLUR_ATTEMPTS && Instant::now() >= retry.after
        })
    }

    fn blur_failed(&mut self, ctx: &Context, url: &str, large: bool) {
        let retry = self.retry_blur.entry((url.to_owned(), large)).or_insert(BlurRetry { attempts: 0, after: Instant::now() });
        retry.attempts = retry.attempts.saturating_add(1);
        if retry.attempts < MAX_BLUR_ATTEMPTS {
            let delay = Duration::from_secs(1 << retry.attempts);
            retry.after = Instant::now() + delay;
            ctx.request_repaint_after(delay);
        }
    }

    pub fn get(&mut self, u: &str, blur: bool) -> &State {
        if !self.known.contains_key(u) {
            if let Some(q) = &self.queue {
                // later
                let _ = q.send((u.to_owned(), None, blur));
            }
            if blur { self.pending_blur.insert(u.to_owned()); }
            self.known.insert(u.to_owned(),  State::Loading);
        } else if blur && !self.pending_blur.contains(u) && !matches!(self.known.get(u), Some(State::Ready(_, Some(_)))) && self.can_blur(u, false) {
            if let Some(q) = &self.queue {
                let _ = q.send((u.to_owned(), None, true));
            }
            self.pending_blur.insert(u.to_owned());
            if matches!(self.known.get(u), Some(State::Failed)) {
                self.known.insert(u.to_owned(), State::Loading);
            }
        }
        &self.known[u]
    }

    pub fn getbig(&mut self, url: &str, blur: bool) -> &State {
        if self.large.as_ref().is_none_or(|(show, _)| show != url)   {
            let allowed = !blur || self.can_blur(url, true);
            let number_tmp = self.wanted.fetch_add(1, Ordering::Relaxed) + 1;
            if allowed {
                if let Some(qu) = &self.queue {
                    let _ = qu.send((url.to_owned(), Some(number_tmp), blur));
                }
            }
            self.large_blur_pending = blur && allowed;
            self.large = Some((url.to_owned(), if allowed { State::Loading } else { State::Failed }));
        } else if blur && !self.large_blur_pending && !matches!(self.large.as_ref(), Some((_, State::Ready(_, Some(_))))) && self.can_blur(url, true) {
            let number_tmp = self.wanted.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(qu) = &self.queue {
                let _ = qu.send((url.to_owned(), Some(number_tmp), true));
            }
            self.large_blur_pending = true;
            if let Some((_, state)) = &mut self.large {
                if matches!(state, State::Failed) {
                    *state = State::Loading;
                }
            }
        }
        &self.large.get_or_insert_with(|| (url.to_owned(), State::Loading)).1
    }

    pub fn put_away(&mut self) {
        if self.large.take().is_some() {
            self.wanted.fetch_add(1, Ordering::Relaxed);
        }
        self.large_blur_pending = false;
    }

    pub fn got(&mut self, ctx: &Context, link1: String, new_large: bool, blur: bool, image: Option<ImagePair>) {
        if new_large && self.large.as_ref().is_none_or(|(show, _)| *show != link1) {
            return;
        }
        if !blur && (if new_large { self.large_blur_pending } else { self.pending_blur.contains(&link1) }) {
            return;
        }
        if !blur && matches!(if new_large { self.large.as_ref().map(|(_, s)| s) } else { self.known.get(&link1) }, Some(State::Ready(_, Some(_)))) {
            return;
        }
        if blur {
            if new_large { self.large_blur_pending = false; } else { self.pending_blur.remove(&link1); }
            if image.is_none() {
                self.blur_failed(ctx, &link1, new_large);
            } else {
                self.retry_blur.remove(&(link1.clone(), new_large));
            }
        }
        if image.is_none() && matches!(if new_large { self.large.as_ref().map(|(_, s)| s) } else { self.known.get(&link1) }, Some(State::Ready(_, _))) {
            return;
        }
        let state = match image {
            Some(image) => State::Ready(
                ctx.load_texture(link1.clone(), image.clear, SMOOTH),
                image.blurred.map(|blurred| ctx.load_texture(format!("{link1}:blurred"), blurred, SMOOTH)),
            ),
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

fn ftch(s: &str, blur: bool) -> Result<ImagePair> {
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
     Ok(fit(image, SMALL, blur))
}

fn ftchbig(s: &str, blur: bool) -> Result<ImagePair> {
    let (x2, b) = net::get(s, &[], 32 << 20)?;
    if x2 != 200 {
        bail!("HTTP {x2}");
    }
    Ok(fit(image::load_from_memory(&b)?, LARGE, blur))
}

fn fit(image: image::DynamicImage, most: u32, blur: bool) -> ImagePair {
    let image = if image.width().max(image.height()) > most { image.thumbnail(most, most) } else { image }.into_rgba8();
    let size = [image.width() as usize,  image.height() as usize];
    let blurred = blur.then(|| {
        let small = image::imageops::thumbnail(&image, 96, 96);
        let blurred = image::imageops::blur(&small, 12.0);
        ColorImage::from_rgba_unmultiplied([blurred.width() as usize, blurred.height() as usize], &blurred)
    });
    ImagePair {
        clear: ColorImage::from_rgba_unmultiplied(size, &image),
        blurred,
    }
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

