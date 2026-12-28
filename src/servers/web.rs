use super::*;

#[derive(Debug, Default)]
pub struct Outside(pub resolver::DefaultResolver);

impl resolver::Resolver for Outside {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        c: &ureq::config::Config,
        timeout: transport::NextTimeout,
    ) -> Result<resolver::ResolvedSocketAddrs, ureq::Error> {
        let res =   self.0.resolve(uri, c, timeout)?;
        if   c.proxy().is_some_and(|p| p.uri() == uri) {
            return Ok(res);
        }
        let mut  out =  self.empty();
        for address in res.iter().filter(|a| is_pub1(a.ip())) {
            out.push(*address);
        }
        if out.is_empty() { Err(ureq::Error::HostNotFound) } else { Ok(out) }
    }
}

pub fn agent(at: bool) -> ureq::Agent {
    if at {
        return net::agent().clone();
    }
    let cnfg = net::agent().config().clone();
    ureq::Agent::with_parts(cnfg, transport::DefaultConnector::default(), Outside::default())
}

pub fn ishome(urlx: &str) -> bool {
    let Ok(uri) = urlx.parse::<ureq::http::Uri>() else { return true };
    let host = uri.host().unwrap_or_default().trim_matches(['[', ']']).trim_end_matches('.').to_ascii_lowercase();
    match  host.parse::<IpAddr>() {
        Ok(ip) => !is_pub1(ip),
        Err(_) => !host.contains('.') || [".localhost", ".local", ".lan", ".internal"].iter().any(|end| host.ends_with(end)),
    }
}

pub fn foll(s: &str, to: &str) -> Option<String> {
    let (sc, rest) = s.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    let lowe = to.to_ascii_lowercase();
    Some(if lowe.starts_with("http://") || lowe.starts_with("https://") {
        to.into()
    } else if to.starts_with("//") {
        format!("{sc}:{to}")
    } else if to.starts_with('/') {
        format!("{sc}://{host}{to}")
    } else if to.is_empty() || to.split(['/', '?', '#']).next()?.contains(':') {
        return None;
    } else {
        let fp = rest[host.len()..].split(['?', '#']).next()?;
        format!("{sc}://{host}{}/{to}", fp.rsplit_once('/').map_or("", |(f, _)| f))
    })
}

pub fn open(agent:  &ureq::Agent, at: bool, s: &str) -> Result<Option<impl Read + use<>>> {
    let odd = || tr!("The server's host offers something that is not a file for Deadlock");
    let mut s = s.to_owned();
    for _ in 0..6 {
        ensure!(at || !ishome(&s),  odd());
        let host = s.split('/').nth(2).unwrap_or(&s);
        let request = agent.get(&s).config().max_redirects(0).timeout_per_read(Some(Duration::from_secs(20))).build();
        let t2 = request.call().map_err(|e| {
            store::log(&format!("{host}: {e}"));
            anyhow::anyhow!(tr!("Can't reach {0}. Check your connection, then try again", host))
        })?;
        match t2.status().as_u16() {
            200 => return Ok(Some(t2.into_body().into_with_config().limit(LARGEST).reader())),
            301 | 302 | 303 | 307 | 308 => {
                let to = t2.headers().get("location").and_then(|to| to.to_str().ok());
                s = to.and_then(|to| foll(&s, to.trim())).with_context(odd)?;
            }
            403 | 404 | 410 => return Ok(None),
            status => bail!(tr!("{0} did not provide the file (HTTP {1})", host, status)),
        }
    }
    bail!(odd())
}
