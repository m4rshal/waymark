use crate::{Result, valid};
use serde::{
    Deserializer,
    de::{self, MapAccess, Visitor},
};
use std::{
    collections::{BTreeMap, HashSet},
    fmt, fs,
    io::Write,
    path::Path,
};
use tempfile::NamedTempFile;

pub type Bookmarks = BTreeMap<String, String>;

// 通常のマップへの変換で同名キーが消える前に検査する。
struct Records;
impl<'de> Visitor<'de> for Records {
    type Value = Bookmarks;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("登録名と絶対パスのオブジェクト")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Bookmarks, A::Error> {
        let mut result = Bookmarks::new();
        let mut seen = HashSet::new();
        while let Some((name, path)) = map.next_entry::<String, String>()? {
            if !valid(&name)
                || !seen.insert(name.to_lowercase())
                || !Path::new(&path).is_absolute()
                || path.chars().any(char::is_control)
            {
                return Err(de::Error::custom(format!("不正または重複した登録: {name}")));
            }
            result.insert(name, path);
        }
        Ok(result)
    }
}
pub fn read(file: &Path) -> Result<Bookmarks> {
    let raw = fs::read_to_string(file)?;
    let mut json = serde_json::Deserializer::from_str(raw.strip_prefix('\u{feff}').unwrap_or(&raw));
    let data = (&mut json)
        .deserialize_map(Records)
        .and_then(|data| json.end().map(|_| data))
        .map_err(|e| format!("データ破損 {}: {e}", file.display()))?;
    Ok(data)
}
pub fn save(file: &Path, data: &Bookmarks, replace: bool) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(file.parent().ok_or("保存先が不正です")?)?;
    serde_json::to_writer_pretty(&mut tmp, data)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(file)?;
    } else {
        tmp.persist_noclobber(file)?;
    }
    Ok(())
}
