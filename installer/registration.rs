use super::*;
use std::os::windows::ffi::OsStrExt;
use std::process::Command;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\m4rshal.Waymark";
const PS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\m4rshal.Waymark";
const OWNER: &str = "m4rshal.Waymark";
const NAMES: [&str; 9] = [
    "WaymarkOwner", "DisplayName", "DisplayVersion", "Publisher", "InstallLocation",
    "UninstallString", "QuietUninstallString", "URLInfoAbout", "NoModify",
];

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(key: isize, subkey: *const u16, options: u32, access: u32, out: *mut isize) -> i32;
    fn RegQueryValueExW(key: isize, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}
struct Key(isize);
impl Drop for Key {
    fn drop(&mut self) { unsafe { RegCloseKey(self.0); } }
}
fn read_key() -> Result<Option<Key>> {
    let mut handle = 0;
    let status = unsafe {
        RegOpenKeyExW(0x80000001u32 as i32 as isize, wide(PS_KEY).as_ptr(), 0, 0x20019 | 0x0100, &mut handle)
    };
    match status {
        0 => Ok(Some(Key(handle))),
        2 => Ok(None),
        n => Err(io::Error::from_raw_os_error(n).into()),
    }
}
fn read_value(key: &Key, name: &str) -> Result<Option<(u32, Vec<u8>)>> {
    let mut kind = 0;
    let mut size = 0;
    let name = wide(name);
    let code = unsafe { RegQueryValueExW(key.0, name.as_ptr(), std::ptr::null_mut(), &mut kind, std::ptr::null_mut(), &mut size) };
    if code == 2 { return Ok(None); }
    if code != 0 { return Err(io::Error::from_raw_os_error(code).into()); }
    if size > 65536 { return fail("登録情報が大きすぎます。"); }
    let mut data = vec![0; size as usize];
    let code = unsafe { RegQueryValueExW(key.0, name.as_ptr(), std::ptr::null_mut(), &mut kind, data.as_mut_ptr(), &mut size) };
    if code != 0 { return Err(io::Error::from_raw_os_error(code).into()); }
    data.truncate(size as usize);
    Ok(Some((kind, data)))
}
fn string_value(key: &Key, name: &str) -> Result<Option<String>> {
    let Some((kind, data)) = read_value(key, name)? else { return Ok(None); };
    if kind != 1 || data.len() % 2 != 0 { return fail("登録情報の形式が不正です。"); }
    let units: Vec<u16> = data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0],b[1]])).collect();
    Ok(Some(String::from_utf16(&units)?.trim_end_matches('\0').to_owned()))
}
fn reg(args: &[&str]) -> Result<()> {
    // PATH 上の別プログラムを実行しない。
    let system = std::env::var_os("SystemRoot").ok_or_else(|| io::Error::other("SystemRoot がありません。"))?;
    let result = Command::new(PathBuf::from(system).join("System32").join("reg.exe")).args(args).output()?;
    if !result.status.success() { return fail(format!("レジストリ操作に失敗しました: {}", result.status)); }
    Ok(())
}
fn set(name: &str, kind: &str, value: &str) -> Result<()> {
    reg(&["add", KEY, "/v", name, "/t", kind, "/d", value, "/f", "/reg:64"])
}
fn delete() -> Result<()> {
    if read_key()?.is_some() { reg(&["delete", KEY, "/f", "/reg:64"])?; }
    Ok(())
}
fn snapshot() -> Result<Option<Vec<(&'static str, String, String)>>> {
    let Some(key) = read_key()? else { return Ok(None); };
    if string_value(&key, "WaymarkOwner")?.as_deref() != Some(OWNER) {
        return fail("管理対象外の製品登録があります。");
    }
    let mut values = Vec::new();
    for name in NAMES {
        if name == "NoModify" {
            if let Some((kind,data)) = read_value(&key,name)? {
                if kind != 4 || data.len()!=4 { return fail("製品登録の形式が不正です。"); }
                values.push((name,"REG_DWORD".into(),u32::from_le_bytes(data.try_into().unwrap()).to_string()));
            }
        } else if let Some(value) = string_value(&key,name)? {
            values.push((name,"REG_SZ".into(),value));
        }
    }
    Ok(Some(values))
}
fn restore(old: &Option<Vec<(&'static str,String,String)>>) -> Result<()> {
    if let Some(values) = old {
        for name in NAMES {
            if !values.iter().any(|v| v.0 == name) {
                if let Some(key) = read_key()? {
                    if read_value(&key,name)?.is_some() {
                        drop(key);
                        reg(&["delete",KEY,"/v",name,"/f","/reg:64"])?;
                    }
                }
            }
        }
        for (name,kind,value) in values { set(name,kind,value)?; }
        Ok(())
    } else { delete() }
}
fn register(exe: &Path, root: &Path) -> Result<()> {
    let exe = exe.to_str().ok_or_else(|| io::Error::other("導入先を文字列に変換できません。"))?;
    let root = root.to_str().ok_or_else(|| io::Error::other("導入先を文字列に変換できません。"))?;
    for (name,value) in [
        ("WaymarkOwner", OWNER), ("DisplayName","Waymark"), ("DisplayVersion",VERSION),
        ("Publisher","m4rshal"), ("InstallLocation",root),
        ("URLInfoAbout","https://github.com/m4rshal/waymark"),
    ] { set(name,"REG_SZ",value)?; }
    set("UninstallString","REG_SZ",&format!("\"{exe}\" uninstall"))?;
    set("QuietUninstallString","REG_SZ",&format!("\"{exe}\" uninstall --silent"))?;
    set("NoModify","REG_DWORD","1")
}

pub(super) fn apply(doc: &Path, action: &str) -> Result<()> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("LOCALAPPDATA がありません。"))?);
    if !local.is_absolute() { return fail("LOCALAPPDATA が不正です。"); }
    let root = local.join("WaymarkSetup");
    let marker = root.join(".waymark-setup-owned");
    if exists(&root)? {
        if !root.is_dir() || !exists(&marker)? || !marker.is_file() || fs::read(&marker)? != OWNER.as_bytes() {
            return fail("管理対象外の Setup ディレクトリがあります。");
        }
    } else if action != "uninstall" {
        fs::create_dir(&root)?;
        fs::write(&marker,OWNER)?;
    }
    // 製品登録と永続 Setup の操作を同じロックで直列化する。
    let _lock = if exists(&root)? {
        let path = root.join(".setup.lock");
        exists(&path)?;
        let file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path)?;
        file.try_lock()?;
        Some(file)
    } else { None };
    let old = snapshot()?;
    if let Some(key) = read_key()? {
        if let Some(v) = string_value(&key,"DisplayVersion")? {
            if parse_version(&v)? > parse_version(VERSION)? { return fail("新しい版は古い Setup で変更できません。"); }
        }
    }
    let mut exe = root.join(format!("Waymark-Setup-{VERSION}.exe"));
    let mut created = false;
    if action != "uninstall" {
        let source = std::env::current_exe()?;
        let bytes = fs::read(source)?;
        // 開発版と正式版の同一バージョンでも、安全に別ファイルへ配置する。
        // 実行中の旧 Setup を上書きせず、登録先だけを切り替える。
        let mut suffix = 0u32;
        loop {
            if !exists(&exe)? {
                let mut file = OpenOptions::new().write(true).create_new(true).open(&exe)?;
                let write = file.write_all(&bytes).and_then(|()| file.sync_all());
                drop(file);
                if let Err(e) = write { let _ = fs::remove_file(&exe); return Err(e.into()); }
                created = true;
                break;
            }
            if !exe.is_file() { return fail("Setup の配置先がファイルではありません。"); }
            if fs::read(&exe)? == bytes { break; }
            suffix = suffix.checked_add(1).ok_or_else(|| io::Error::other("Setup の配置先が不足しています。"))?;
            exe = root.join(format!("Waymark-Setup-{VERSION}-{suffix}.exe"));
        }
    }
    let result = transact_with(doc,action, || {
        let operation = if action == "uninstall" { delete() } else { register(&exe,&root) };
        if operation.is_err() {
            if let Err(e) = restore(&old) { eprintln!("製品登録の復旧失敗: {e}"); }
        }
        operation
    });
    if result.is_err() && created { let _ = fs::remove_file(&exe); }
    // 実行中の EXE は Windows で削除できないため、登録解除後も Setup を保持する。
    result
}
