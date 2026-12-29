use super::*;

pub fn str13(v: &Value, a1: &str) -> String {
    v[a1].as_str().unwrap_or_default().trim().to_owned()
}

pub fn ftch(path: &str, q: &[(&str, &str)]) -> Result<Value> {
    let (stat, vl) = ask(path, q)?;
    acc1(stat, vl)
}

pub fn ask(pth: &str, query: &[(&str, &str)]) -> Result<(u16, Value)> {
    let (statuss1, bdy) = net::get(&format!("{API}/{pth}"), query, 32 << 20)?;
    parse_answer(statuss1, &bdy)
}

// Only the RemoteInstall endpoint carries a pairing key in its URL. Do not
// follow even same-origin redirects: a redirect can change both host and scheme.
pub fn ask_remote(member: u64, key: &str, alias: &str) -> Result<(u16, Value)> {
    let url = format!("{API}/RemoteInstall/{member}/{key}/{alias}");
    let (status, body) = net::get_secret(&url, &[], 32 << 20)?;
    parse_remote_answer(status, &body)
}

fn parse_remote_answer(status: u16, body: &[u8]) -> Result<(u16, Value)> {
    if (300..400).contains(&status) {
        bail!(tr!("GameBanana refused the request (HTTP {0})", status));
    }
    parse_answer(status, body)
}

#[cfg(test)]
mod remote_tests {
    use super::*;

    #[test]
    fn redirect_responses_are_rejected_without_using_location_or_body() {
        for status in [301, 302, 303, 307, 308] {
            // Redirect responses do not need to be JSON; never parse them as
            // queue responses or disclose a Location containing the key.
            let error = parse_remote_answer(status, b"redirect to http://elsewhere/secret").unwrap_err();
            assert!(format!("{error:#}").contains(&status.to_string()));
            assert!(!format!("{error:#}").contains("secret"));
        }
    }
}

fn parse_answer(statuss1: u16, bdy: &[u8]) -> Result<(u16, Value)> {
    let v =
        serde_json::from_slice(&bdy).with_context(|| tr!("GameBanana sent an answer that can't be read (HTTP {0})", statuss1))?;
    Ok((statuss1, v))
}

pub fn acc1(s: u16, value: Value) -> Result<Value> {
    match s {
        200 => Ok(value),
        404 => bail!(tr!("this page no longer exists on GameBanana")),
        429 => bail!(tr!("GameBanana is limiting requests. Wait a minute and try again")),
        _ => bail!(tr!("GameBanana refused the request (HTTP {0}, {1})", s, str13(&value, "_sErrorCode"))),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub small: String,
    pub full: String,
}

pub fn imgs(r: &Value) -> impl Iterator<Item = Picture> + '_ {
    r["_aPreviewMedia"]["_aImages"].as_array().into_iter().flatten().filter_map(|pic| {
        let fulls1 = pic["_sFile"].as_str()?;
        let u = |ff: &str| Some(format!("{}/{ff}", pic["_sBaseUrl"].as_str()?));
        let pictu = Picture { small: u(pic["_sFile530"].as_str().unwrap_or(fulls1))?, full: u(fulls1)? };
        pictu.small.starts_with("https://images.gamebanana.com/").then_some(pictu)
    })
}

pub fn aud(recor: &Value) -> Option<String> {
    let url = recor["_aPreviewMedia"]["_aMetadata"]["_sAudioUrl"].as_str()?;
    url.starts_with("https://files.gamebanana.com/").then(|| url.to_owned())
}

pub fn item(rcrd: &Value, k: Kind) -> Option<Item> {
    let names = ["_aSubCategory", "_aCategory", "_aSuperCategory", "_aRootCategory"];
    let mut names = names.iter().filter_map(|key| rcrd[key]["_sName"].as_str());
    let first = names.clone().next().unwrap_or_default();
    let cat = names.find(|nm| crate::heroes::bynm(nm).is_some()).unwrap_or(first);
    Some(Item {
        kind: k,
        id: rcrd["_idRow"].as_u64()?,
        name: rcrd["_sName"].as_str()?.trim().to_owned(),
        author: str13(&rcrd["_aSubmitter"], "_sName"),
        category: cat.to_owned(),
        thumb: imgs(rcrd).next().map(|p| p.small),
        audio: aud(rcrd),
        mature: rcrd["_sInitialVisibility"].as_str().is_some_and(|v| v != "show"),
        obsolete: rcrd["_bIsObsolete"].as_bool().unwrap_or(false),
        likes: rcrd["_nLikeCount"].as_u64().unwrap_or(0),
        updated: ["_tsDateUpdated", "_tsDateAdded"].iter().find_map(|key| rcrd[key].as_u64()).unwrap_or(0),
    })
}

pub fn page(vl: &Value, k: Kind) -> Result<Page> {
    let records = vl["_aRecords"].as_array().context(tr!("GameBanana sent an unexpected answer"))?;
    let ha_files = |r: &&Value| r["_bHasFiles"].as_bool() != Some(false);
    Ok(Page {
        items: records.iter().filter(ha_files).filter_map(|r| item(r, k)).collect(),
        total: vl["_aMetadata"]["_nRecordCount"].as_u64().unwrap_or(0),
        last: records.is_empty() || vl["_aMetadata"]["_bIsComplete"].as_bool().unwrap_or(false),
    })
}

pub fn brws(q:  &Query, n: usize) -> Result<Page> {
    let (n, per_page) = (n.to_string(), PER_PAGE.to_string());
    let categ = q.category.map(|c| c.to_string());
    let s = format!("contains,{}", q.text.trim());
    let mut p = vec![("_aFilters[Generic_Game]", DEADLOCK), ("_nPerpage", &per_page), ("_nPage", &n), ("_sSort",  q.sort.api())];

    if let Some(categ) = &categ {
        p.push(("_aFilters[Generic_Category]", categ));
    }
    if !q.text.trim().is_empty() {
        p.push(("_aFilters[Generic_Name]", &s));
    }
    page(&ftch(&format!("{}/Index", q.kind.api()), &p)?, q.kind)
}

pub fn cats(kind:   Kind, prnt: Option<u64>) -> Result<Vec<Category>> {
    let prnt =  prnt.map(|p| p.to_string());

    let scp3 = match &prnt {
        Some(id) => ("_idCategoryRow", id.as_str()),
        None => ("_idGameRow", DEADLOCK),
    };
    let value = ftch(&format!("{}/Categories", kind.api()), &[scp3, ("_sSort", "a_to_z"), ("_bShowEmpty", "false")])?;
    let rows2 = value.as_array().context(tr!("GameBanana sent an unexpected answer"))?;
    Ok(rows2
        .iter()
        .filter_map(|r|  {
            Some(Category {
                id: r["_idRow"].as_u64()?,
                name: r["_sName"].as_str()?.to_owned(),
                children: r["_nCategoryCount"].as_u64().unwrap_or(0) > 0,
            })
        })
        .collect())
}

pub fn files(value: &Value) -> Vec<Download> {
    let mut files: Vec<Download> = value
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["_bIsArchived"].as_bool() != Some(true))
        .filter_map(|f| {
            let url = f["_sDownloadUrl"].as_str()?;
            Some(Download {
                id: f["_idRow"].as_u64()?,
                name: f["_sFile"].as_str()?.to_owned(),
                size: f["_nFilesize"].as_u64().unwrap_or(0),
                downloads: f["_nDownloadCount"].as_u64().unwrap_or(0),
                url: url.starts_with("https://gamebanana.com/").then(|| url.to_owned())?,
                md5: str13(f, "_sMd5Checksum"),
                note: pln1(&str13(f, "_sDescription")),
                added: f["_tsDateAdded"].as_u64().unwrap_or(0),
                flagged: !matches!(f["_sAvResult"].as_str(), Some("clean") | None)
                    || !matches!(f["_sAnalysisResult"].as_str(), Some("ok") | None),
            })
        })
        .collect();
       files.sort_by_key(|f| std::cmp::Reverse(f.added));
    files
}

pub fn det2(k: Kind, id: u64) ->   Result<Details> {
    // meh
    let value = ftch(&format!("{}/{id}/ProfilePage", k.api()), &[])?;
    let flag = |key: &str| value[key].as_bool().unwrap_or(false);
    if flag("_bIsTrashed") || flag("_bIsWithheld") || flag("_bIsPrivate") {
        bail!(tr!("this mod was removed or hidden on GameBanana"));
    }
    if value["_aGame"]["_idRow"].as_u64().is_some_and(|gm1| gm1.to_string() != DEADLOCK) {
        bail!(tr!("this mod is for a different game"));
    }
    Ok(Details {
        item: item(&value,  k).context(tr!("GameBanana sent an unexpected answer"))?,
        images: imgs(&value).collect(),
        short: pln1(&str13(&value, "_sDescription")),
        text: pln1(&str13(&value,  "_sText")),
        downloads: value["_nDownloadCount"].as_u64().unwrap_or(0),
        files: files(&value["_aFiles"]),
    })
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub pic: Option<String>,
}

pub fn member(id: u64) -> Result<Member> {
    let v = ftch(&format!("Member/{id}/ProfilePage"), &[])?;
    let pic = v["_sAvatarUrl"].as_str().filter(|u| u.starts_with("https://images.gamebanana.com/"));
    Ok(Member { name: v["_sName"].as_str().context(tr!("GameBanana sent an unexpected answer"))?.to_owned(), pic: pic.map(Into::into) })
}
