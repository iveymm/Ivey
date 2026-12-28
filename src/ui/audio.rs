use super::{Answer, App, Msg};
use crate::net;
use anyhow::{Context, Result, bail};
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

#[derive(Default)]
pub struct State {
    now: Option<(String, u64)>,
    pub seen: bool,
    current: Arc<AtomicU64>,
}

impl App {
    pub(super) fn  plng(&self, url: &str) -> bool {
        self.audio.now.as_ref().is_some_and(|(t1, _)| t1 == url)
    }

    pub(super) fn lstn(&mut self, bb: &str) {
        let stp = self.plng(bb);
        self.mute();
        if stp {
            return;
        }
        let number = self.next();
        let current2 = self.audio.current.clone();
        current2.store(number, Ordering::Relaxed);
        self.audio.now = Some((bb.to_owned(), number));
        self.audio.seen = true;
        let bb = bb.to_owned();
        self.spawn(move || {
            let gng = || current2.load(Ordering::Relaxed) == number;
            Msg::Heard { number, result: super::ans1(play(&bb, gng)) }
        });
    }

    pub(super) fn mute(&mut self)   {
        self.audio.current.store(0, Ordering::Relaxed);
        self.audio.now = None;
    }

    pub(super) fn muteunsn(&mut self) {
        if !std::mem::take(&mut self.audio.seen) {
            self.mute();
        }
    }

    pub(super) fn hrd(&mut self, n: u64, resu: Answer<()>) {
        if self.audio.now.as_ref().is_some_and(|(_,  now)| *now == n) {
            self.audio.now = None;
             if let Err(e) = resu {
                self.fail(e);
            }
        }
    }
}

fn play(url: &str, zz: impl Fn() -> bool) -> Result<()> {
    let (stts, b) = net::get(url, &[], 32 << 20)?;
    if stts != 200 {
        bail!(tr!("GameBanana has no sample of this sound (HTTP {0})", stts));
    }
    if !zz() {
        return Ok(());
    }
    let sound2 = rodio::Decoder::try_from(Cursor::new(b)).context(tr!("This sample can't be played"))?;
    let lost2 = Arc::new(AtomicBool::new(false));
        let qq = lost2.clone();
    let mut device = rodio::DeviceSinkBuilder::from_default_device()
        .map(|device| {
            device.with_error_callback(move |e: rodio::cpal::Error| {
                let typ = e.kind();
                if matches!(typ, rodio::cpal::ErrorKind::DeviceNotAvailable | rodio::cpal::ErrorKind::StreamInvalidated) {
                    qq.store(true, Ordering::Relaxed);
                }
            })
        })
        .and_then(|device| device.open_sink_or_fallback())
        .context(tr!("No sound output was found"))?;
    device.log_on_drop(false);
    let player = rodio::Player::connect_new(device.mixer());
    player.set_volume(0.5);
    player.append(sound2);
    while zz() && !player.empty() {
        if lost2.load(Ordering::Relaxed) {
            bail!(tr!("The sound output was disconnected"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if zz() {
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}
