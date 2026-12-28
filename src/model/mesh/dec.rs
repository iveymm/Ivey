use super::*;

pub fn buf2(rs:  &Resource,  abt2: &Value, verte: bool, left: &mut usize) -> Result<Buffer> {
     let hz = |key2: &str| abt2.get(key2).index().with_context(|| tr!("the file is cut short"));
    let (cnt, size) = (hz("m_nElementCount")?, hz("m_nElementSizeInBytes")?);
    let fields = abt2.get("m_inputLayoutFields").list().iter().map(|f| {
        let names1 = match f.get("m_pSemanticName") {
            Value::Text(t) => t.to_string(),
            my_other => String::from_utf8_lossy(&my_other.bytes()).trim_end_matches('\0').to_owned(),
        };
        let hz = f.get("m_nSemanticIndex").int();
        Field {
            name: fld1nm(&names1, hz),
            format: f.get("m_Format").int(),
            offset: f.get("m_nOffset").index().unwrap_or(usize::MAX / 2),
        }
    });
    let fields = fields.collect();
    let insides1;
    let (data, p) = if let Value::Null = abt2.get("m_pData") {
        ensure!(
            !abt2.get("m_bCompressedZ3").flg() && !abt2.get("m_bMeshoptIndexSequence").flg(),
            tr!("ivey can't read this kind of file")
        );
        let data = rs.blk(hz("m_nBlockIndex")?)?;
        (data, [abt2.get("m_bCompressedZSTD").flg(), abt2.get("m_bMeshoptCompressed").flg()])
    } else {
        insides1 = abt2.get("m_pData").bytes();
        (&insides1[..], [false, insides1.len() != cnt.saturating_mul(size)])
    };
    unpk(data, cnt, size,  fields, verte, p, left)
}

pub fn fld1nm(a_name: &str, number: i64) -> String {
    let a_name = a_name.to_uppercase();
    let a_name = if a_name == "BLENDWEIGHTS" { "BLENDWEIGHT".into() } else { a_name };
    if number == 0 { a_name } else { format!("{a_name}{number}") }
}

pub fn unpk(
    new_data: &[u8],
    count: usize,
    size: usize,
    fields: Vec<Field>,
    the_vertex: bool,
    [zipped, packed]: [bool; 2],
    left: &mut usize,
) -> Result<Buffer> {
    let bytes = count.saturating_mul(size);
    *left =   left.checked_sub(bytes).with_context(|| tr!("the file is too large to show"))?;
    ensure!(if the_vertex { size > 0 } else { size == 2 || size == 4 }, tr!("ivey can't read this kind of file"));
    let unzipped2;
    let new_data = if zipped {
        unzipped2 = if packed { zut(new_data, bytes + bytes / 4 + 1024)? } else { zstd(new_data, bytes)? };
        &unzipped2
    } else {
        new_data
    };
    let new_data = match (packed, the_vertex) {
        (false, _) => new_data.get(..bytes).with_context(|| tr!("the file is cut short"))?.to_vec(),
        (true, true) => meshopt::verts(new_data, count, size)?,
        (true, false) if size == 2 => {
            meshopt::tris(new_data, count)?.iter().flat_map(|i| (*i as u16).to_le_bytes()).collect()
        }
        (true, false) => meshopt::tris(new_data, count)?.iter().flat_map(|i| i.to_le_bytes()).collect(),
    };
    cut(new_data.len() >= bytes)?;
    Ok(Buffer { count, size, fields, data: new_data })
}

pub fn zut(data: &[u8], most: usize) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(most.min(MAX_BYTES));
    ruzstd::decoding::FrameDecoder::new().decode_all_to_vec(data,  &mut out)?;
    Ok(out)
}

pub fn tgthr(blck_2: &[u8]) -> Result<(Vec<Buffer>, Vec<Buffer>)> {
    let mut head = Reader(blck_2);
    let mut l = MAX_BYTES;
    let mut lst = |vert: bool| -> Result<Vec<Buffer>> {
        let hr = blck_2.len() - head.0.len();
        let (offset, coun) = (head.size()?, head.size()?);
        cut(coun <= blck_2.len() / 24)?;
        ensure!(coun <= MAX_PARTS, tr!("the file is too large to show"));
        (0..coun)
            .map(|i| {
                let at = hr + offset + i * 24;
                let mut r = Reader::at(blck_2, at)?;
                let (coun, s) = (r.size()?, r.u32()?);
                let (fieat, fiel, data_at, length) = (r.size()?, r.size()?, r.size()?, r.size()?);
                cut(fiel <= blck_2.len() / 56)?;
                ensure!(fiel <= 64, tr!("the file is too large to show"));
                let fiel = (0..fiel).map(|f| {
                    let mut r = Reader::at(blck_2, at + 8 + fieat + f * 56)?;
                    let name = r.take(32)?;
                    let name = String::from_utf8_lossy(name.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
                    let n = r.u32()?;
                    Ok(Field { name: fld1nm(&name, n.into()), format: r.u32()?.into(), offset: r.size()? })
                });
                  let fiel = fiel.collect::<Result<_>>()?;
                let data = Reader::at(blck_2, at + 16 + data_at)?.take(length)?;
                let bytes = (s & 0x3FF_FFFF) as usize;
                let wh = length >= coun.saturating_mul(bytes);
                unpk(data, coun, bytes, fiel,  vert, [!wh && s & 0x800_0000 != 0, !wh && s & 0x400_0000 == 0], &mut l)
            })
            .collect()
    };
    Ok((lst(true)?,  lst(false)?))
}

