use super::*;

pub const LIBRARY: &str = "https://api.deadlockmods.app/api/v2/crosshairs";

#[derive(Debug, Clone)]
pub struct Shared {
    pub name: String,
    pub author: String,
    pub crosshair: Crosshair,
}

pub fn rd_lib(bts: &[u8]) -> Result<Vec<Shared>> {
    let v: serde_json::Value = serde_json::from_slice(bts).context(tr!("the list of crosshairs can't be read"))?;
    let mut res: Vec<Shared> = Vec::new();
     for e in v.as_array().context(tr!("the list of crosshairs can't be read"))? {

        let config = &e["config"];
        let mut crosshair = Crosshair::default();
        let mut my_whole = true;
        for (nme, frm) in [
            ("pip_gap", &config["gap"]),
            ("pip_width", &config["width"]),
            ("pip_height", &config["height"]),
            ("pip_opacity", &config["pipOpacity"]),
            ("pip_gap_static", &config["pipGapStatic"]),
            ("dot_opacity", &config["dotOpacity"]),
            ("dot_outline_opacity", &config["dotOutlineOpacity"]),
            ("color_r", &config["color"]["r"]),
            ("color_g", &config["color"]["g"]),
            ("color_b", &config["color"]["b"]),
        ] {
            let i = NAMES.iter().position(|(n, _)| *n == nme);
            my_whole &= i.is_some_and(|i| crosshair.set(i, &frm.to_string()));
        }
        crosshair.border = if config["pipBorder"].as_bool() == Some(true) { 1.0 } else { 0.0 };
        let t = |ky: &str| {
            let t = e[ky].as_str().unwrap_or_default();
            let t = t.replace(|c: char| ('\u{1f000}'..='\u{1ffff}').contains(&c) || "\u{fe0f}\u{200d}".contains(c), "");
            t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect::<String>()
        };
        if my_whole && res.iter().all(|other| other.crosshair != crosshair) {
            res.push(Shared { name: t("name"), author: t("userName"), crosshair });
        }
    }
    ensure!(!res.is_empty(), tr!("the list of crosshairs is empty"));
    Ok(res)
}

pub fn lib4(refresh: bool) -> Result<Vec<Shared>> {
    net::daily(LIBRARY, "crosshairs.json", refresh, rd_lib, |st| {
        tr!("the list of crosshairs is unavailable (HTTP {0})", st)
    })
}
