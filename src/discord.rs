use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::io::{Read, Write};

const APPLICATION: &str = "1276737795012165766";

const HANDSHAKE: u32  = 0;
const FRAME: u32 = 1;
// temp
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

const MAX_FRAME: u32 = 1024 * 1024;

pub trait Stream: Read + Write + Send {}
impl<T: Read + Write + Send> Stream for T {}

pub struct Discord {
    stream: Box<dyn Stream>,
    counter: u64,
}

impl Discord {
    pub fn conn() -> Result<Self> {
        Self::greet(open().context("Discord isn't running")?)
    }

    fn greet(stream: Box<dyn Stream>) -> Result<Self> {
        let mut nw = Self { stream, counter: 0 };
        nw.send(HANDSHAKE, &json!({ "v": 1, "client_id": APPLICATION }))?;
        let (typ, resp) = nw.recv3()?;
        ensure!(typ == FRAME && resp["evt"] == "READY", "Discord refused: {}", resp["message"]);
        Ok(nw)
    }

    pub fn show(&mut self, actvt: &Value) -> Result<()> {
        self.counter  += 1;
        let nnc = self.counter.to_string();
        let a = json!({ "pid": std::process::id(), "activity": actvt });
        self.send(FRAME, &json!({ "cmd": "SET_ACTIVITY", "args": a, "nonce": nnc }))?;
        for _ in 0..100 {
            let (a_kind, answers1) = self.recv3()?;


            match a_kind {
                PING => self.send(PONG, &answers1)?,
                CLOSE => bail!("Discord closed the connection: {}", answers1["message"]),
                _ if answers1["nonce"] != nnc.as_str() => {}
                _ if answers1["evt"]  == "ERROR" => bail!("Discord refused: {}", answers1["data"]["message"]),
                _ => return Ok(()),
            }
        }
        bail!("Discord did not answer")
    }

    fn send(&mut self, knd: u32, y: &Value) -> Result<()> {
        let bd = serde_json::to_vec(y)?;
        let mut f =  Vec::with_capacity(bd.len() + 8);
        f.extend(knd.to_le_bytes());
        f.extend(u32::try_from(bd.len())?.to_le_bytes());
        f.extend(bd);
        self.stream.write_all(&f)?;
        Ok(self.stream.flush()?)
    }

    fn recv3(&mut self) -> Result<(u32, Value)> {
        let mut numb = || -> Result<u32> {
            let mut bytes_x = [0; 4];
            self.stream.read_exact(&mut bytes_x)?;
            Ok(u32::from_le_bytes(bytes_x))
        };
        let (kind, length) = (numb()?, numb()?);
        ensure!(length <= MAX_FRAME, "Discord's answer makes no sense");
        let mut body = vec![0; length as usize];
        self.stream.read_exact(&mut body)?;
        Ok((kind, serde_json::from_slice(&body)?))
    }
}

#[cfg(windows)]
fn open() -> Option<Box<dyn Stream>> {
    (0..10).find_map(|i| {
        let pp = std::fs::File::options().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")).ok()?;
        Some(Box::new(Pipe(pp)) as Box<dyn Stream>)
    })
}


#[cfg(windows)]
struct Pipe(std::fs::File);

#[cfg(windows)]
impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};
        for _ in 0..250  {
            let mut waiti1 = 0;
            unsafe { PeekNamedPipe(HANDLE(self.0.as_raw_handle()), None, 0, None, Some(&mut waiti1), None) }?;
            if waiti1 > 0 {
                return self.0.read(buf);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        Err(std::io::ErrorKind::TimedOut.into())
    }
}

#[cfg(windows)]
impl Write for Pipe {
    fn write(&mut self, bts2: &[u8]) -> std::io::Result<usize> {
        self.0.write(bts2)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(not(windows))]
fn open() -> Option<Box<dyn Stream>> {
    use std::os::unix::net::UnixStream;
    use std::time::Duration;
    socks().find_map(|pth| {
        let strm = UnixStream::connect(pth).ok()?;
        let patience = Some(Duration::from_secs(5));
        strm.set_read_timeout(patience).ok()?;
        strm.set_write_timeout(patience).ok()?;
        Some(Box::new(strm) as Box<dyn Stream>)
    })
}

#[cfg(not(windows))]
fn socks() -> impl Iterator<Item = std::path::PathBuf> {
    use std::path::PathBuf;
    const INSIDE: [&str; 6] = [
        "",
        "app/com.discordapp.Discord",
        "app/com.discordapp.DiscordCanary",
        "app/dev.vencord.Vesktop",
        "snap.discord",
        "snap.discord-canary",
    ];
    let vr = |name| std::env::var_os(name).map(PathBuf::from).filter(|p: &PathBuf| p.is_absolute());
    let mut dirs: Vec<PathBuf>   = ["XDG_RUNTIME_DIR", "TMPDIR",  "TMP", "TEMP"].into_iter().filter_map(vr).collect();
    dirs.push("/tmp".into());
    dirs.into_iter().flat_map(|dr| {
        INSIDE.into_iter().flat_map(move |in1| {
            let dr = dr.join(in1);
            (0..10).map(move |i| dr.join(format!("discord-ipc-{i}")))
        })
    })
}
