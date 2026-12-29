use crate::gamebanana::{Kind, Link};
use anyhow::Result;

const SCHEME: &str = "ivey";
// what gamebanana calls us. TODO ask them
pub const ALIAS: &str = "Ivey";

#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    Get(Link),
    Pair { member: u64, key: String },
}

fn cut(txt: &str) -> Option<&str> {
    txt.trim().strip_prefix(SCHEME)?.strip_prefix(':')
}

pub fn is(txt: &str) -> bool {
    cut(txt).is_some()
}

pub fn read(txt: &str) -> Option<Ask> {
    let rest = cut(txt)?.trim_start_matches('/').replace("%2C", ",");
    if let Some(r) = rest.strip_prefix("registerKey,") {
        let (m, key) = r.trim_end_matches('/').split_once(',')?;
        let ok = (1..=128).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
        return ok.then_some(Ask::Pair { member: m.parse().ok()?, key: key.to_owned() });
    }
    entry(&rest).map(Ask::Get)
}

// only the numbers are used, the address itself is never trusted
pub fn entry(txt: &str) -> Option<Link> {
    let mut p = txt.trim().split(',');
    let (url, k, id) = (p.next()?, p.next()?, p.next()?);
    if p.next().is_some() {
        return None;
    }
    let url = url.strip_prefix("https://gamebanana.com/")?;
    let f = url.strip_prefix("mmdl/").or(url.strip_prefix("dl/"))?;
    let kind = match k.to_ascii_lowercase().as_str() {
        "mod" => Kind::Mod,
        "sound" => Kind::Sound,
        _ => return None,
    };
    let (id, file): (u64, u64) = (id.trim_end_matches('/').parse().ok()?, f.parse().ok()?);
    (id > 0 && file > 0).then_some(Link { kind, id, file: Some(file) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_one_click_mod_sound_and_pair() {
        assert_eq!(
            read("ivey:https://gamebanana.com/mmdl/123,Mod,456"),
            Some(Ask::Get(Link { kind: Kind::Mod, id: 456, file: Some(123) }))
        );
        assert_eq!(
            read("ivey://https://gamebanana.com/dl/78,Sound,90/"),
            Some(Ask::Get(Link { kind: Kind::Sound, id: 90, file: Some(78) }))
        );
        assert_eq!(read("ivey:registerKey%2C42%2Cabc-DEF_9"), Some(Ask::Pair { member: 42, key: "abc-DEF_9".into() }));
    }

    #[cfg(not(windows))]
    #[test]
    fn removing_our_default_preserves_other_mime_entries() {
        let input = "[Added Associations]\nx-scheme-handler/ivey=other.desktop;\n[Default Applications]\nx-scheme-handler/other=other.desktop;\nx-scheme-handler/ivey=ivey-links.desktop;\n";
        let expected = "[Added Associations]\nx-scheme-handler/ivey=other.desktop;\n[Default Applications]\nx-scheme-handler/other=other.desktop;\n";
        assert_eq!(super::sys::without_default(input, "ivey-links.desktop"), Some(expected.into()));
        assert_eq!(super::sys::without_default(input, "io.github.iveymm.ivey.desktop"), None);
    }

    #[test]
    fn rejects_other_origins_and_malformed_payloads() {
        for value in [
            "https://gamebanana.com/mmdl/1,Mod,2",
            "ivey:registerKey,42,../secret",
            "ivey:registerKey,42,",
            "ivey:https://gamebanana.com.evil/mmdl/1,Mod,2",
            "ivey:https://gamebanana.com/mmdl/1,Mod,2,extra",
            "ivey:https://gamebanana.com/mmdl/0,Mod,2",
            "ivey:https://gamebanana.com/mmdl/1,Mod,0",
        ] {
            assert!(read(value).is_none(), "accepted {value}");
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use super::*;
    use anyhow::{Context, bail};
    use std::process::Command;

    const FILE: &str = "ivey-links.desktop";
    const FLATPAK_FILE: &str = "io.github.iveymm.ivey.desktop";
    const OWNER: &str = "X-Ivey-OneClick=true";
    const PREVIOUS: &str = "ivey-links.previous";

    fn flatpak() -> bool {
        std::path::Path::new("/.flatpak-info").is_file()
    }

    fn mime(args: &[&str]) -> Result<String> {
        // A sandbox's xdg-mime edits its private mimeapps.list, not the host's.
        let mut command = if flatpak() {
            let mut cmd = Command::new("flatpak-spawn");
            cmd.args(["--host", "xdg-mime"]);
            cmd
        } else {
            Command::new("xdg-mime")
        };
        let o = command.args(args).output().context(tr!("xdg-mime is missing. Install xdg-utils"))?;
        if !o.status.success() {
            bail!("xdg-mime: {}", String::from_utf8_lossy(&o.stderr).trim());
        }
        Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned())
    }

    const TY: &str = "x-scheme-handler/ivey";

    fn state() -> std::path::PathBuf {
        crate::store::dir().join(if flatpak() { "ivey-flatpak.previous" } else { PREVIOUS })
    }

    // Only touch our own entry under [Default Applications]. Preserve unrelated
    // sections/handlers; never remove a default changed by another application.
    pub(super) fn without_default(text: &str, target: &str) -> Option<String> {
        let mut in_defaults = false;
        let mut changed = false;
        let mut out = String::new();
        for line in text.split_inclusive('\n') {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_defaults = trimmed == "[Default Applications]";
            }
            if in_defaults
                && trimmed
                    .split_once('=')
                    .is_some_and(|(key, value)| key.trim() == TY && value.trim().trim_end_matches(';') == target)
            {
                changed = true;
            } else {
                out.push_str(line);
            }
        }
        changed.then_some(out)
    }

    fn mimeapps_path() -> Result<std::path::PathBuf> {
        use std::path::PathBuf;
        let config = if flatpak() {
            // Resolve XDG_CONFIG_HOME in the host environment, not the sandbox.
            let output = Command::new("flatpak-spawn")
                .args(["--host", "sh", "-c", "printf '%s' \"${XDG_CONFIG_HOME:-$HOME/.config}\""])
                .output()?;
            if !output.status.success() {
                bail!("cannot locate host mimeapps.list");
            }
            PathBuf::from(String::from_utf8(output.stdout)?)
        } else {
            match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
                Some(path) => path,
                None => crate::store::home().context("home folder was not found")?.join(".config"),
            }
        };
        if !config.is_absolute() {
            bail!("invalid XDG_CONFIG_HOME");
        }
        Ok(config.join("mimeapps.list"))
    }

    fn restore_default(previous: &str, target: &str) -> Result<()> {
        if !previous.is_empty() {
            // An obsolete desktop ID must not be installed as a new default.
            if !previous.ends_with(".desktop") || previous.contains('/') || previous.contains('\\') {
                bail!("invalid saved desktop handler");
            }
            mime(&["default", previous, TY])?;
        } else {
            let path = mimeapps_path()?;
            let text = std::fs::read_to_string(&path)?;
            let updated = without_default(&text, target)
                .context("ivey's default was not found in mimeapps.list; choose another handler in system settings")?;
            // Refuse to rewrite a symlink or a file we cannot safely access.
            if !std::fs::symlink_metadata(&path)?.file_type().is_file() {
                bail!("mimeapps.list is not a regular file");
            }
            std::fs::write(&path, updated)?;
        }
        Ok(())
    }

    pub fn on() -> Result<()> {
        let old = mime(&["query", "default", TY])?;
        let target = if flatpak() { FLATPAK_FILE } else { FILE };
        if !flatpak() {
            let dir = crate::shortcut::apps()?;
            std::fs::create_dir_all(&dir)?;
            let txt = format!(
                "[Desktop Entry]\nType=Application\nName=ivey\nExec={} %u\nNoDisplay=true\nTerminal=false\nMimeType={TY};\n{OWNER}\n",
                crate::shortcut::execln()?
            );
            let path = dir.join(FILE);
            if let Ok(meta) = std::fs::symlink_metadata(&path) {
                if !meta.file_type().is_file() {
                    bail!("ivey-links.desktop is not a regular file");
                }
            }
            if let Ok(old) = std::fs::read_to_string(&path) {
                if !old.lines().any(|line| line == OWNER) {
                    bail!("ivey-links.desktop belongs to another application");
                }
            }
            if std::fs::read_to_string(&path).ok().as_ref() != Some(&txt) {
                std::fs::write(&path, txt)?;
                let _ = Command::new("update-desktop-database").arg(&dir).output();
            }
        }
        if old != target {
            let state = state();
            if !state.exists() {
                std::fs::create_dir_all(crate::store::dir())?;
                std::fs::write(&state, &old)?;
            }
            mime(&["default", target, TY])?;
        }
        Ok(())
    }

    pub fn off() -> Result<()> {
        let target = if flatpak() { FLATPAK_FILE } else { FILE };
        let state = state();
        let current = mime(&["query", "default", TY])?;
        if current != target {
            // A user selected another handler; do not revert that choice.
            let _ = std::fs::remove_file(&state);
        } else if let Ok(previous) = std::fs::read_to_string(&state) {
            restore_default(&previous, target)?;
            std::fs::remove_file(&state)?;
        } else {
            bail!("no saved previous handler; choose another default in system settings");
        }
        // The Flatpak desktop file is package-managed, not ours to delete.
        if !flatpak() {
            let dir = crate::shortcut::apps()?;
            let path = dir.join(FILE);
            if let Ok(old) = std::fs::read_to_string(&path) {
                if old.lines().any(|line| line == OWNER) {
                    std::fs::remove_file(path)?;
                    let _ = Command::new("update-desktop-database").arg(&dir).output();
                }
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use anyhow::bail;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, KEY_READ, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegDeleteTreeW, RegGetValueW,
        RegOpenKeyExW, RegSetKeyValueW,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    const KEY: PCWSTR = w!("Software\\Classes\\ivey");
    const COMMAND: PCWSTR = w!("Software\\Classes\\ivey\\shell\\open\\command");
    const OWNER: PCWSTR = w!("IveyOneClickOwner");

    fn get(key: PCWSTR, name: PCWSTR) -> Result<Option<String>> {
        let mut data = [0u16; 4096];
        let mut size = (data.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_SZ, None, Some(data.as_mut_ptr().cast()), Some(&mut size))
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        status.ok()?;
        let count = size as usize / 2;
        Ok(Some(String::from_utf16(&data[..count.saturating_sub(1)])?))
    }

    fn key_exists(root: HKEY, path: PCWSTR) -> Result<bool> {
        let mut key = HKEY(std::ptr::null_mut());
        let status = unsafe { RegOpenKeyExW(root, path, None, KEY_READ, &mut key) };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(false);
        }
        status.ok()?;
        unsafe { RegCloseKey(key) }.ok()?;
        Ok(true)
    }

    fn command() -> Result<String> {
        Ok(format!("\"{}\" \"%1\"", std::env::current_exe()?.display()))
    }

    fn owned_by_current_exe() -> Result<bool> {
        Ok(get(KEY, OWNER)?.as_deref() == Some("1") && get(COMMAND, PCWSTR::null())?.as_deref() == Some(command()?.as_str()))
    }

    fn set(k: PCWSTR, name: PCWSTR, val: &str) -> Result<()> {
        let v = HSTRING::from(val);
        let len = (v.len() as u32 + 1) * 2;
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, k, name, REG_SZ.0, Some(v.as_ptr().cast()), len) }.ok()?;
        Ok(())
    }

    pub fn on() -> Result<()> {
        // Never seize an existing machine or user scheme belonging to another app.
        if (key_exists(HKEY_CURRENT_USER, KEY)? || key_exists(HKEY_CLASSES_ROOT, w!("ivey"))?) && !owned_by_current_exe()? {
            bail!("ivey: protocol is registered by another application; select ivey in Windows Default apps");
        }
        set(KEY, PCWSTR::null(), &format!("URL:{SCHEME}"))?;
        set(KEY, w!("URL Protocol"), "")?;
        set(COMMAND, PCWSTR::null(), &command()?)?;
        set(KEY, OWNER, "1")
    }

    pub fn off() -> Result<()> {
        if owned_by_current_exe()? {
            match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, KEY) } {
                ERROR_FILE_NOT_FOUND => Ok(()),
                e => Ok(e.ok()?),
            }
        } else {
            Ok(())
        }
    }
}

pub use sys::{off, on};
