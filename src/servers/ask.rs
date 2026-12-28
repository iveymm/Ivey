use super::*;

pub const ABOUT: &[u8] = b"\xff\xff\xff\xffTSource Engine Query\0";

pub fn ping(server: &[String]) -> HashMap<String, u32> {
    let mut wait: Vec<SocketAddr> = server.iter().filter_map(|s| s.parse().ok()).filter(SocketAddr::is_ipv4).collect();
    let mut out = HashMap::new();
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else { return out };
    let mut buf = [0; 2048];
    for _ in 0..2  {
        let mut xx = HashMap::new();
         for address in &wait {
            if sock.send_to(ABOUT, address).is_ok() {
                xx.insert(*address, Instant::now());
            }
        }
        let end = Instant::now() + Duration::from_millis(1000);
        while !xx.is_empty()
            && let Some(l) = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())
        {
            let _ = sock.set_read_timeout(Some(l));
            if let Ok((_, frm)) = sock.recv_from(&mut buf)
                && let Some(at) = xx.remove(&frm)
            {
                out.insert(frm.to_string(), at.elapsed().as_millis() as u32);
            }
        }
        wait.retain(|a| xx.contains_key(a));
    }
    out
}

pub fn ask(serve3: SocketAddr, question: &[u8], l: u8) -> Result<Option<Vec<u8>>> {
    let socket = UdpSocket::bind(if serve3.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
    let end = Instant::now() + Duration::from_millis(2000);
    let mut nmbr = [0xff; 4];
    let mut echo = false;
    let mut bufs1 = [0; 4096];
    while Instant::now() < end {
        let sent2 = socket.send_to(&[question, &nmbr].concat(), serve3);
        sent2.with_context(|| tr!("There is no server at {0}", serve3))?;
        let again = (Instant::now() + Duration::from_millis(500)).min(end);


        while let Some(left) = again.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            socket.set_read_timeout(Some(left))?;
            let Ok((length, from)) = socket.recv_from(&mut bufs1) else { continue };
            if from != serve3 {
                continue;
            }
            match &bufs1[..length] {
                [0xff, 0xff, 0xff, 0xff, b'A', a, b, c, d, ..] => {
                    nmbr = [*a, *b, *c, *d];
                    echo = true;
                    break;
                }

                [0xff, 0xff, 0xff, 0xff, f1, rst @ ..] if *f1 == l && (echo || serve3.ip().is_loopback())  => {
                    return Ok(Some(rst.to_vec()));
                }
                _ => {}
            }
        }
    }
    Ok(None)
}

pub fn rls4(foo: SocketAddr) -> Result<HashMap<String, String>> {
    let resp = ask(foo, b"\xff\xff\xff\xffV", b'E')?.unwrap_or_default();
    let mut words = resp.get(2..).unwrap_or_default().split(|b| *b == 0).map(|w| String::from_utf8_lossy(w).into_owned());
    let mut out = HashMap::new();
    while let (Some(name1), Some(value_x)) = (words.next(), words.next()) {
        out.insert(name1, value_x);
    }
    // temp
    Ok(out)
}

pub fn get_about(ans: &[u8], addrss_2: SocketAddr) -> Option<Server> {
    let mut parts_x = ans.get(1..)?.splitn(5, |b| *b == 0);
    let mut text = || Some(tdy(&String::from_utf8_lossy(parts_x.next()?)));
    let (nm, my_map, _, _) = (text()?, text()?, text()?, text()?);
    let [_, _,  plrs, zz, _, _, _, locked, ..] = parts_x.next()? else { return None };
    let (plrs, zz) = (u32::from(*plrs), u32::from(*zz));
    Some(Server {
        name: nm,
        address: addrss_2.to_string(),
        map: my_map,
        region: String::new(),
        players: plrs,
        most: zz,
        locked: *locked == 1,
    })
}
