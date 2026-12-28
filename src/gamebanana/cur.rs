use super::*;

#[derive(Debug, Clone, Default)]
pub struct Current {
    pub files: Vec<Download>,
    pub obsolete: bool,
    pub gone: bool,
}

pub fn cur3(knd: Kind, is1: &[u64]) -> Result<HashMap<u64, Current>> {
    curfrom(is1, |is1| {
        let is1 = is1.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let prprts = "_idRow,_aFiles,_bIsObsolete,_bIsTrashed,_bIsWithheld,_bIsPrivate";
        ask(&format!("{}/Multi", knd.api()), &[("_csvRowIds", &is1), ("_csvProperties", prprts)])
    })
}

pub fn curfrom(ids: &[u64], q: impl Fn(&[u64]) -> Result<(u16, Value)>) -> Result<HashMap<u64, Current>> {
    let mut bb =   HashMap::new();
    for chunk in ids.chunks(40) {
        let mut chunk = chunk.to_vec();
        while !chunk.is_empty() {
            let (s, v) = q(&chunk)?;
               if let Some(missing) = miss(&v).filter(|id| chunk.contains(id)) {
                chunk.retain(|id| *id != missing);
                bb.insert(missing, Current { gone: true, ..Current::default() });
                continue;
            }
            for rw in acc1(s, v)?.as_array().into_iter().flatten()   {
                let flag = |k: &str| rw[k].as_bool().unwrap_or(false);
                if let Some(id) = rw["_idRow"].as_u64() {
                    let the_gone = flag("_bIsTrashed") || flag("_bIsWithheld") || flag("_bIsPrivate");
                    let f = if the_gone { Vec::new() } else { files(&rw["_aFiles"]) };
                    bb.insert(id, Current { files: f, obsolete: flag("_bIsObsolete"), gone: the_gone });
                }
            }
            break;
        }
    }
    Ok(bb)
}

pub fn miss(value3: &Value) -> Option<u64> {
    let err1 = &value3["_aErrorData"]["_csvRowIds"];
    if err1["_sErrorCode"].as_str() != Some("NO_SUCH_RECORD") {
        return None;
    }
    let dgts = err1["_sErrorMessage"].as_str()?.split(|c: char| !c.is_ascii_digit()).find(|parts1| !parts1.is_empty())?;
    dgts.parse().ok()
}
