use super::*;

pub fn tdy(txt2: &str) -> String {
    let odd2 =
        |c: &char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}');
    let txt2: String = txt2.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !odd2(c)).take(120).collect();
    txt2.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

pub fn get_list(qq: &[u8]) -> Result<Vec<Server>> {
     let value: Value = serde_json::from_slice(qq)?;
    let arr = value["servers"].as_array().context("no servers in the answer")?;
    let rd = |s: &Value| {
        let text = |k: &str| tdy(s[k].as_str().unwrap_or_default());
        let number_val = |k: &str| s[k].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
        let address = s["connect_code"].as_str()?.parse::<SocketAddr>().ok()?;
        (address.port() > 0 && is_pub1(address.ip()) && s["visibility"].as_str() != Some("unlisted")).then(|| Server {
            name: text("name"),
            address: address.to_string(),
            map: text("map"),
            region: text("source_region").to_uppercase(),
            players: number_val("player_count"),
            most: number_val("max_players"),
            locked: s["password_protected"].as_bool() == Some(true),
        })
    };
    let mut se: Vec<Server> = arr.iter().filter_map(rd).collect();
    se.sort_by_cached_key(|s| (!s.named(), std::cmp::Reverse(s.players),   s.name.to_lowercase()));
    Ok(se)
}

pub fn list() -> Result<Vec<Server>> {
    let (s, b) = net::get(LIST, &[], 16 << 20)?;
    ensure!(s == 200, tr!("The list of servers is not available right now (HTTP {0})", s));
    get_list(&b).context(tr!("The list of servers can't be read"))
}

pub fn rd_addr(text: &str) -> Option<String> {
    let text = text.trim();
    let text = text.strip_prefix("connect ").or(text.strip_prefix("steam://connect/")).unwrap_or(text).trim();
    if let Ok(a) = text.parse::<SocketAddr>() {
        return (a.port() > 0).then(|| a.to_string());
    }
    if let Ok(ip) = text.parse::<Ipv4Addr>() {
        return Some(SocketAddr::new(ip.into(), DEFAULT_PORT).to_string());
    }
    let (h, aa) = text.split_once(':')?;
    let good_2 = h.len() <= 253 && h.contains('.') && !h.starts_with(['.', '-']);
    let good_2  =  good_2 && h.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b));
    let good_2 = good_2 && h.rsplit('.').next().is_some_and(|last| last.bytes().any(|b| b.is_ascii_alphabetic()));
    (good_2 && aa.parse::<u16>().is_ok_and(|p| p > 0)).then(|| text.to_ascii_lowercase())
}

pub fn resolv(addr: &str) -> Result<SocketAddr> {
    let fnd: Vec<SocketAddr> = addr.to_socket_addrs().with_context(|| tr!("There is no server at {0}", addr))?.collect();
     let best = fnd.iter().find(|a| a.is_ipv4()).or(fnd.first());
    best.copied().with_context(|| tr!("There is no server at {0}", addr))
}

pub fn is_pub1(ip: IpAddr) -> bool {
       match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_documentation()
                || a == 0
                || a >= 224
                || (a ==  100 && (64..128).contains(&b))
                || (a == 192 && b ==  0 && c == 0))
        }
        IpAddr::V6(ip) => {
            let s = ip.segments();
            let inner  = |hgh: u16, l: u16| {
                let ([a, b], [c, d]) = (hgh.to_be_bytes(), l.to_be_bytes());
                is_pub1(Ipv4Addr::new(a, b, c, d).into())
            };
             match s {
                [0, 0, 0, 0, 0, 0xffff | 0, hgh, l] | [0x64, 0xff9b, 0, 0, 0, 0, hgh, l] => inner(hgh, l),
                [0x2002, hgh, l, ..] => inner(hgh, l),
                [0x2001, 0 | 0xdb8, ..]  => false,
                [first, ..] => first & 0xe000 == 0x2000,
            }

        }
    }
}

