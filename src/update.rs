// https://ibb.co/Kj5ZptKb
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

const API: &str = "https://api.github.com/repos/iveymm/Ivey/releases/latest";
const RELEASES: &str = "https://github.com/iveymm/Ivey/releases/";
const MAX_PACKAGE: u64 = 512 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Package {
    Windows,
    Deb,
    Rpm,
    Flatpak,
}

impl Package {
    fn filename(self, version: &str) -> String {
        match self {
            Self::Windows => "ivey-windows-x64-setup.exe".into(),
            Self::Deb => format!("ivey_{version}_amd64.deb"),
            Self::Rpm => format!("ivey-{version}-1.x86_64.rpm"),
            Self::Flatpak => format!("ivey-{version}-x86_64.flatpak"),
        }
    }
}

#[derive(Clone, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Clone)]
pub struct Offer {
    pub version: String,
    pub page: String,
    asset: Asset,
    digest: [u8; 32],
}

fn version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let parse = |p: &str| {
        if p.is_empty() || p.len() > 19 || !p.bytes().all(|b| b.is_ascii_digit()) || (p.len() > 1 && p.starts_with('0')) {
            return None;
        }
        p.parse().ok()
    };
    let result = [parse(parts.next()?)?, parse(parts.next()?)?, parse(parts.next()?)?];
    parts.next().is_none().then_some(result)
}

fn sha256(text: &str) -> Option<[u8; 32]> {
    let hex = text.strip_prefix("sha256:")?.as_bytes();
    if hex.len() != 64 {
        return None;
    }
    let nibble = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    };
    let mut out = [0; 32];
    for (i, dst) in out.iter_mut().enumerate() {
        *dst = nibble(hex[i * 2])? << 4 | nibble(hex[i * 2 + 1])?;
    }
    Some(out)
}

fn cache_path(base: &Path, offer: &Offer) -> PathBuf {
    let hash: String = offer.digest.iter().map(|b| format!("{b:02x}")).collect();
    base.join(format!("{}-{hash}", offer.version)).join(&offer.asset.name)
}

fn clean_stale_parts(dir: &Path, name: &str) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let filename = entry.file_name();
        let filename = filename.to_string_lossy();
        if !filename.starts_with(&format!("{name}.")) || !filename.ends_with(".part") {
            continue;
        }
        if entry.file_type().is_ok_and(|kind| kind.is_file())
            && entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|modified| modified.elapsed().ok())
                .is_some_and(|age| age > Duration::from_secs(24 * 60 * 60))
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn staging_file(dir: &Path, name: &str) -> Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    for _ in 0..128 {
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{name}.{}.{}.{}.part", std::process::id(), timestamp, serial));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).context(tr!("Could not stage installer")),
        }
    }
    anyhow::bail!(tr!("Could not stage installer"))
}

fn select(release: Release, package: Package, installed: &str) -> Result<Option<Offer>> {
    ensure!(!release.draft && !release.prerelease, tr!("Latest release is not stable"));
    let latest = version(&release.tag_name).context(tr!("Invalid release version"))?;
    let current = version(installed).context(tr!("Invalid installed version"))?;
    if latest <= current {
        return Ok(None);
    }
    let ver = release.tag_name.strip_prefix('v').unwrap_or(&release.tag_name);
    ensure!(release.html_url == format!("{RELEASES}tag/{}", release.tag_name), tr!("Unexpected release page"));
    let name = package.filename(ver);
    let mut found = release.assets.into_iter().filter(|a| a.name == name);
    let asset = found.next().context(tr!("No installer for the selected package format in this release"))?;
    ensure!(found.next().is_none(), tr!("Duplicate installer in release"));
    ensure!(asset.size > 0 && asset.size <= MAX_PACKAGE, tr!("Installer size is invalid"));
    ensure!(
        asset.browser_download_url == format!("{RELEASES}download/{}/{name}", release.tag_name),
        tr!("Unexpected installer URL")
    );
    let digest = asset
        .digest
        .as_deref()
        .and_then(sha256)
        .context(tr!("Release does not contain a valid SHA-256 digest for this installer"))?;
    Ok(Some(Offer { version: ver.to_owned(), page: release.html_url, asset, digest }))
}

fn agent() -> Agent {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    Agent::config_builder()
        .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
        .https_only(true)
        .max_redirects(5)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent(concat!("ivey/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

pub fn check(package: Package) -> Result<Option<Offer>> {
    ensure!(cfg!(target_arch = "x86_64"), tr!("No release installer is available for this CPU architecture"));
    let mut response = agent()
        .get(API)
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .call()
        .context(tr!("Could not check GitHub releases"))?;
    ensure!(response.status().as_u16() == 200, tr!("GitHub releases returned HTTP {0}", response.status()));
    let body = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_vec()
        .context(tr!("Release response is too large or incomplete"))?;
    select(serde_json::from_slice(&body).context(tr!("Invalid GitHub release response"))?, package, env!("CARGO_PKG_VERSION"))
}

fn transfer<R: Read, W: Write>(mut source: R, mut output: W, expected_size: u64, expected_hash: &[u8; 32]) -> Result<()> {
    ensure!(expected_size > 0 && expected_size <= MAX_PACKAGE, tr!("Installer size is invalid"));
    let mut hash = Sha256::new();
    let mut total = 0u64;
    let mut buf = [0; 64 * 1024];
    loop {
        let count = source.read(&mut buf).context(tr!("Installer download interrupted"))?;
        if count == 0 {
            break;
        }
        total += count as u64;
        ensure!(total <= expected_size, tr!("Installer exceeded its declared size"));
        hash.update(&buf[..count]);
        output.write_all(&buf[..count]).context(tr!("Could not save installer"))?;
    }
    ensure!(total == expected_size, tr!("Installer was truncated"));
    ensure!(hash.finalize().as_slice() == expected_hash, tr!("Installer SHA-256 mismatch"));
    output.flush().context(tr!("Could not flush installer"))?;
    Ok(())
}

pub fn download(offer: &Offer) -> Result<PathBuf> {
    let base = crate::store::dir().join("updates");
    let path = cache_path(&base, offer);
    let dir = path.parent().context(tr!("Installer cache path has no parent"))?;
    fs::create_dir_all(&dir).context(tr!("Could not create update directory"))?;
    if path.exists() {
        verify_download(offer, &path)?;
        return Ok(path);
    }
    clean_stale_parts(&base, &offer.asset.name);
    clean_stale_parts(dir, &offer.asset.name);
    let mut response = agent()
        .get(&offer.asset.browser_download_url)
        .config()
        .timeout_global(Some(Duration::from_secs(600)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .call()
        .context(tr!("Installer download could not start"))?;
    ensure!(response.status().as_u16() == 200, tr!("Installer download returned HTTP {0}", response.status()));
    if let Some(size) = response.body().content_length() {
        ensure!(size == offer.asset.size, tr!("Installer content length differs from release metadata"));
    }
    let (staged, mut file) = staging_file(dir, &offer.asset.name)?;
    let result = (|| {
        transfer(response.body_mut().as_reader(), &mut file, offer.asset.size, &offer.digest)?;
        file.sync_all().context(tr!("Could not sync installer"))?;
        drop(file);
        fs::hard_link(&staged, &path)
            .context(tr!("A verified installer already exists or could not be placed; remove it before retrying"))?;
        fs::remove_file(&staged).context(tr!("Could not remove installer staging file"))?;
        Ok(path.clone())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

pub fn verify_download(offer: &Offer, path: &Path) -> Result<()> {
    let file = File::open(path).context(tr!("Installer is no longer available"))?;
    let mut sink = std::io::sink();
    transfer(file, &mut sink, offer.asset.size, &offer.digest)
}

#[cfg(windows)]
pub fn handoff(offer: &Offer, path: &Path) -> Result<()> {
    ensure!(!crate::steam::on14(), tr!("Close Deadlock before running setup"));
    let _stay = crate::store::try_lock("stays.lock")
        .context(tr!("Could not check ivey's background process"))?
        .context(tr!("Quit ivey's background tray process before running setup"))?;
    SETUP_STARTED.store(true, Ordering::Release);
    let result = (|| {
        ensure!(path == cache_path(&crate::store::dir().join("updates"), offer), tr!("Unexpected installer path"));
        verify_download(offer, path)?;
        ensure!(path.file_name().is_some_and(|n| n == "ivey-windows-x64-setup.exe"), tr!("Unexpected installer filename"));
        ensure!(!crate::steam::on14(), tr!("Close Deadlock before running setup"));
        std::process::Command::new(path).spawn().context(tr!("Could not start the Windows setup program"))?;
        Ok(())
    })();
    if result.is_err() {
        SETUP_STARTED.store(false, Ordering::Release);
    }
    result
}

#[cfg(windows)]
static SETUP_STARTED: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
pub fn installer_started() -> bool {
    SETUP_STARTED.load(Ordering::Acquire)
}
