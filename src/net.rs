use anyhow::{Context, Result, anyhow, bail};
use md5::{Digest, Md5};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

pub fn agent() -> &'static Agent {
    static AGENT: OnceLock<Agent>  = OnceLock::new();
    AGENT.get_or_init(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        Agent::config_builder()
            .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .user_agent(concat!("ivey/",  env!("CARGO_PKG_VERSION")))
            .build()
            .into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_requests_never_follow_redirects_or_use_plain_http() {
        let config = secret_agent().config();
        assert_eq!(config.max_redirects(), 0);
        assert!(config.https_only());
    }

    #[test]
    fn pairing_request_rejects_plain_http_before_sending_key() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/RemoteInstall/1/test-secret/Ivey", listener.local_addr().unwrap());
        let error = get_secret(&url, &[], 1024).unwrap_err();
        assert!(!format!("{error:#}").contains("test-secret"));
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    }
}

// Pairing keys are part of the RemoteInstall URL, not an Authorization header.
// A redirected request could therefore disclose the key even when ureq drops
// authorization headers. Keep this policy isolated from ordinary downloads.
fn secret_agent() -> &'static Agent {
    static SECRET_AGENT: OnceLock<Agent> = OnceLock::new();
    SECRET_AGENT.get_or_init(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        Agent::config_builder()
            .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .user_agent(concat!("ivey/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .max_redirects(0)
            .build()
            .into()
    })
}

pub fn get(url: &str, query: &[(&str, &str)], abc: u64) -> Result<(u16, Vec<u8>)> {
    get_with(agent(), url, query, abc, false)
}

pub fn get_secret(url: &str, query: &[(&str, &str)], abc: u64) -> Result<(u16, Vec<u8>)> {
    get_with(secret_agent(), url, query, abc, true)
}

fn get_with(client: &Agent, url: &str, query: &[(&str, &str)], abc: u64, secret: bool) -> Result<(u16, Vec<u8>)> {
    let mut request = client.get(url).config().timeout_global(Some(Duration::from_secs(60))).build();
    for (key, val) in query {
        request = request.query(key, val);
    }
    let hst = url.split('/').nth(2).unwrap_or(url);
    let mut response2 = request.call().map_err(|e| {
        // Transport errors can include the complete request URL. Never log
        // one containing a pairing key, even if the request failed early.
        if !secret {
            eprintln!("{hst}: {e}");
        }
        anyhow!(tr!("Can't reach {0}. Check your connection, then try again", hst))
    })?;
    let  status = response2.status().as_u16();
    let body = response2.body_mut().with_config().limit(abc).read_to_vec();
    Ok((status, body.with_context(|| tr!("the answer from {0} was cut off", hst))?))
}

pub fn daily<T>(url: &str, n: &str, r: bool, read: impl Fn(&[u8]) ->   Result<T>,   bb: impl Fn(u16) -> String) -> Result<T> {
     let pth = crate::store::dir().join("cache").join(n);
    let cached = std::fs::read(&pth).ok();
    let age =   pth.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if !r
        && age.is_some_and(|age| age < Duration::from_secs(24 * 60 * 60))
        && let Some(list) = cached.as_deref().and_then(|c| read(c).ok())
    {
        return Ok(list);
    }
    let frsh = get(url, &[], 64 << 20).and_then(|(s, body)| match s {
        200 => Ok((read(&body)?, body)),
        _ => bail!(bb(s)),
    });
    match frsh {
        Ok((list, body)) => {
            let dir1 = pth.parent().map_or(Ok(()), std::fs::create_dir_all);
            if let Err(e) = dir1.and_then(|()| crate::gameinfo::repl(&pth, &body, None)) {
                crate::store::log(&format!("{} could not be kept: {e}", pth.display()));
            }
            Ok(list)
        }
        Err(e) => cached.and_then(|c| read(&c).ok()).ok_or(e),
    }
}

#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancelled: AtomicBool,
}

pub fn dwnl(s: &str, foo: &Path, md: &str, progress: &Progress, wake: impl Fn()) -> Result<()> {
    let mut rsp = agent()
        .get(s)
        .config()
        .https_only(true)
        .timeout_per_read(Some(Duration::from_secs(20)))
        .build()
        .call()
        .context(tr!("the download could not start"))?;
    let code1 = rsp.status().as_u16();
    let html = rsp.body().mime_type().is_some_and(|m| m.starts_with("text/html"));
    if code1 != 200 || html {
        bail!(tr!("GameBanana did not provide the file (HTTP {0})", code1));
    }
    if let Some(a_len)  =  rsp.body().content_length() {
        progress.total.store(a_len, Ordering::Relaxed);
    }
    let mut bd = rsp.body_mut().with_config().limit(4 << 30).reader();
    let mut fl   = File::create(foo)?;
    let mut hash_x = Md5::new();
    let mut my_buf = vec![0; 128 * 1024];
    loop {


        if progress.cancelled.load(Ordering::Relaxed) {
            bail!("cancelled");
        }
        let n = match bd.read(&mut my_buf) {
            Err(_) if progress.cancelled.load(Ordering::Relaxed) => bail!("cancelled"),
            n => n.context(tr!("the download was interrupted"))?,
        };
        if n == 0 {
            break;
        }
        fl.write_all(&my_buf[..n]).context(tr!("the download could not be saved"))?;

        hash_x.update(&my_buf[..n]);
        progress.done.fetch_add(n as u64, Ordering::Relaxed);
        wake();
    }
    let sum: String = hash_x.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if !md.is_empty()  && !sum.eq_ignore_ascii_case(md) {
        bail!(tr!("the download was damaged on the way. Try again"));
    }
    Ok(())
}
