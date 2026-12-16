use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("WAYMARK_SETUP_VERSION");
const FILES: [(&str, &[u8]); 4] = [
    ("waymark.exe", include_bytes!(env!("WAYMARK_SETUP_EXE"))),
    ("Waymark.psd1", include_bytes!("../Waymark.psd1")),
    ("Waymark.psm1", include_bytes!("../Waymark.psm1")),
    (".waymark-installed", b"Waymark"),
];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(io::Error::other(message.into()).into())
}

#[cfg(windows)]
fn documents() -> Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    #[repr(C)]
    struct Guid {
        a: u32,
        b: u16,
        c: u16,
        d: [u8; 8],
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: usize, out: *mut *mut u16) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemFree(ptr: *mut std::ffi::c_void);
    }
    let id = Guid {
        a: 0xfdd39ad0, b: 0x238f, c: 0x46af,
        d: [0xad, 0xb4, 0x6c, 0x85, 0x48, 0x03, 0x69, 0xc7],
    };
    let mut ptr = std::ptr::null_mut();
    // Windows の既知フォルダー API でリダイレクト済みの場所も取得する。
    unsafe {
        let hr = SHGetKnownFolderPath(&id, 0, 0, &mut ptr);
        if hr < 0 || ptr.is_null() {
            if !ptr.is_null() { CoTaskMemFree(ptr.cast()); }
            return fail(format!("Documents を取得できません: {hr:#x}"));
        }
        let mut len = 0;
        while *ptr.add(len) != 0 { len += 1; }
        let path = PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(ptr, len)));
        CoTaskMemFree(ptr.cast());
        Ok(path)
    }
}

#[cfg(not(windows))]
fn documents() -> Result<PathBuf> { fail("Windows 専用です。") }

fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    { meta.file_type().is_symlink() }
}

fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if linked(&meta) { return fail(format!("リンクを変更できません: {}", path.display())); }
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

// 管理外ファイルがある場合は削除や上書きを行わない。
fn inspect(path: &Path) -> Result<bool> {
    if !exists(path)? { return Ok(false); }
    if !path.is_dir() { return fail(format!("ディレクトリではありません: {}", path.display())); }
    let marker = path.join(".waymark-installed");
    if !exists(&marker)? || !marker.is_file() || fs::read(&marker)? != b"Waymark" {
        return fail(format!("管理対象外: {}", path.display()));
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let meta = fs::symlink_metadata(entry.path())?;
        if linked(&meta) || !meta.is_file() || !FILES.iter().any(|(n, _)| name == *n) {
            return fail(format!("管理外の項目: {}", entry.path().display()));
        }
    }
    Ok(true)
}

fn manifest_version(path: &Path) -> Result<Option<(u64,u64,u64)>> {
    let manifest = path.join("Waymark.psd1");
    if !exists(&manifest)? { return Ok(None); }
    let s = fs::read_to_string(manifest)?;
    let v = s.lines().find_map(|l| {
        let (k, value) = l.split_once('=')?;
        if k.trim() == "ModuleVersion" { Some(value.trim().trim_matches('\'')) } else { None }
    }).ok_or_else(|| io::Error::other("ModuleVersion が不明です。"))?;
    Ok(Some(parse_version(v)?))
}

fn parse_version(v: &str) -> Result<(u64,u64,u64)> {
    let p: Vec<u64> = v.split('.').map(str::parse).collect::<std::result::Result<_,_>>()?;
    if p.len() != 3 { return fail("バージョン形式が不正です。"); }
    Ok((p[0],p[1],p[2]))
}

fn stage(path: &Path) -> Result<()> {
    fs::create_dir(path)?;
    for (name, bytes) in FILES {
        let mut file = OpenOptions::new().write(true).create_new(true).open(path.join(name))?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    Ok(())
}

fn remove_own(path: &Path) -> Result<()> {
    if !exists(path)? { return Ok(()); }
    for (name, _) in FILES {
        let p = path.join(name);
        if exists(&p)? { fs::remove_file(p)?; }
    }
    fs::remove_dir(path)?;
    Ok(())
}

struct Target {
    dest: PathBuf,
    staged: PathBuf,
    backup: PathBuf,
    installed: bool,
    moved: bool,
    applied: bool,
}

fn transact_with(doc: &Path, action: &str, finalize: impl FnOnce() -> Result<()>) -> Result<()> {
    let mut targets = Vec::new();
    let mut locks: Vec<File> = Vec::new();
    // 先に両方の導入先を検証し、片方だけの更新を避ける。
    for shell in ["WindowsPowerShell", "PowerShell"] {
        let root = doc.join(shell);
        let modules = root.join("Modules");
        for p in [&root, &modules] {
            if exists(p)? && !p.is_dir() { return fail(format!("ディレクトリではありません: {}", p.display())); }
        }
        let dest = modules.join("Waymark");
        if action == "uninstall" && !exists(&modules)? { continue; }
        fs::create_dir_all(&modules)?;
        let lockpath = modules.join(".waymark-setup.lock");
        exists(&lockpath)?;
        let lock = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(lockpath)?;
        lock.try_lock()?;
        locks.push(lock);
        let installed = inspect(&dest)?;
        let staged = modules.join(".waymark-setup-stage");
        let backup = modules.join(".waymark-setup-backup");
        if exists(&staged)? || exists(&backup)? {
            return fail(format!("前回の作業領域が残っています。手動確認が必要です: {}", modules.display()));
        }
        if installed {
            if let Some(v) = manifest_version(&dest)? {
                if v > parse_version(VERSION)? { return fail("ダウングレードは許可されていません。"); }
            }
        }
        targets.push(Target { dest, staged, backup, installed, moved: false, applied: false });
    }
    let operation = (|| -> Result<()> {
        if action != "uninstall" {
            for t in &targets { stage(&t.staged)?; }
        }
        for t in &mut targets {
            if t.installed {
                fs::rename(&t.dest, &t.backup)?;
                t.moved = true;
            }
            if action != "uninstall" {
                fs::rename(&t.staged, &t.dest)?;
                t.applied = true;
            }
        }
        finalize()?;
        Ok(())
    })();
    if let Err(e) = operation {
        for t in targets.iter().rev() {
            if t.applied {
                if let Err(err) = remove_own(&t.dest) { eprintln!("復旧失敗: {err}"); }
            }
            if t.moved {
                if let Err(err) = fs::rename(&t.backup, &t.dest) { eprintln!("復旧失敗: {err}"); }
            }
            if let Err(err) = remove_own(&t.staged) { eprintln!("一時領域の削除失敗: {err}"); }
        }
        return Err(e);
    }
    for t in &targets {
        if t.moved {
            if let Err(e) = remove_own(&t.backup) {
                eprintln!("警告: 導入先の切り替えは完了しましたが旧ファイルを削除できません: {e}");
            }
        }
    }
    drop(locks);
    Ok(())
}

#[cfg(test)]
fn transact(doc: &Path, action: &str) -> Result<()> {
    transact_with(doc, action, || Ok(()))
}

#[cfg(windows)]
mod registration;

fn help() {
    println!("Waymark Setup {VERSION}\nsetup [install|update|repair|uninstall|status] [--silent]\nsetup --help / --version");
}

fn run() -> Result<()> {
    let mut action = None;
    let mut silent = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--silent" if !silent => silent = true,
            "-h" | "--help" => { help(); return Ok(()); }
            "-v" | "--version" => { println!("Waymark Setup {VERSION}"); return Ok(()); }
            "install" | "update" | "repair" | "uninstall" | "status" if action.is_none() => action = Some(arg),
            _ => return fail(format!("不正な引数: {arg}")),
        }
    }
    let action = action.as_deref().unwrap_or("install");
    let doc = documents()?;
    if action == "status" {
        for shell in ["WindowsPowerShell", "PowerShell"] {
            let path = doc.join(shell).join("Modules").join("Waymark");
            if inspect(&path)? {
                match manifest_version(&path)? {
                    Some((a,b,c)) => println!("{shell}: {a}.{b}.{c}"),
                    None => println!("{shell}: バージョン不明"),
                }
            } else { println!("{shell}: 未導入"); }
        }
        return Ok(());
    }
    if !silent {
        println!("Waymark Setup {VERSION}\n対象: {}\n操作: {action}", doc.display());
        print!("続行しますか？ [y/N] ");
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            println!("中止しました。");
            std::process::exit(1602);
        }
    }
    #[cfg(windows)]
    registration::apply(&doc, action)?;
    #[cfg(not(windows))]
    return fail("Windows 専用です。");
    #[cfg(windows)]
    {
        println!("完了しました。登録データは保持されます。新しい PowerShell を起動してください。");
        Ok(())
    }
}

fn main() {
    if let Err(e) = run() { eprintln!("Waymark Setup: {e}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(parse_version("0.10.0").unwrap() > parse_version("0.3.0").unwrap());
        assert!(parse_version("0.3").is_err());
    }
    #[test]
    fn rollback_on_registration_failure() {
        let root = std::env::temp_dir().join(format!("waymark-rollback-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        assert!(transact_with(&root, "install", || fail("登録失敗")).is_err());
        for shell in ["WindowsPowerShell", "PowerShell"] {
            assert!(!root.join(shell).join("Modules").join("Waymark").exists());
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn install_update_remove() {
        let root = std::env::temp_dir().join(format!("waymark-setup-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let data = root.join("bookmarks.json");
        fs::write(&data, b"keep").unwrap();
        transact(&root, "install").unwrap();
        transact(&root, "update").unwrap();
        for shell in ["WindowsPowerShell", "PowerShell"] {
            assert!(inspect(&root.join(shell).join("Modules").join("Waymark")).unwrap());
        }
        let dest = root.join("PowerShell").join("Modules").join("Waymark");
        fs::write(dest.join("foreign"), b"keep").unwrap();
        assert!(transact(&root, "uninstall").is_err());
        assert!(dest.join("foreign").exists());
        fs::remove_file(dest.join("foreign")).unwrap();
        transact(&root, "uninstall").unwrap();
        assert!(!dest.exists());
        assert_eq!(fs::read(data).unwrap(), b"keep");
        fs::remove_dir_all(root).unwrap();
    }
}
