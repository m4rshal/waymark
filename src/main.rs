mod store;
use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};
use store::Bookmarks;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "wm cd|c <name/path>    登録先または明示パスへ移動
wm open|o [name/path]  Explorer で開く（既定は現在地）
wm add <name> [path]   登録（既定は現在地）
wm list|ls             一覧
wm show <name>         登録先を表示
wm remove|rm <name>    削除
wm rename|mv <old> <new>  改名
wm edit <name> <path>  登録先を変更
wm export <file>       新規ファイルに書き出す
wm import <file>       登録を統合
wm help / wm -h / wm --help
wm version / wm -v / wm --version";

fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
}
fn key(data: &Bookmarks, name: &str) -> Option<String> {
    let folded = name.to_lowercase();
    data.keys().find(|k| k.to_lowercase() == folded).cloned()
}
// 先頭の不一致以降が、1文字の追加・削除・置換か隣接文字の入れ替えで一致するか。
fn similar(input: &[char], candidate: &str) -> bool {
    let other: Vec<_> = candidate.to_lowercase().chars().collect();
    if input.len().min(other.len()) < 3 || input.len().abs_diff(other.len()) > 1 {
        return false;
    }
    let first = input.iter().zip(&other).take_while(|(a, b)| a == b).count();
    match (&input[first..], &other[first..]) {
        ([a, x @ ..], [b, y @ ..]) if x.len() == y.len() => {
            x == y
                || matches!((x,y), ([c, rest @ ..],[d, tail @ ..]) if a == d && b == c && rest == tail)
        }
        (x, y) if x.len() > y.len() => &x[1..] == y,
        (x, y) => y.get(1..) == Some(x),
    }
}
fn required(data: &Bookmarks, name: &str) -> Result<String> {
    key(data, name).ok_or_else(|| {
        let input: Vec<_> = name.to_lowercase().chars().collect();
        let candidates: Vec<_> = data
            .keys()
            .filter(|k| similar(&input, k))
            .take(3)
            .map(String::as_str)
            .collect();
        let mut message = format!("未登録: {name}");
        if !candidates.is_empty() {
            message.push_str(&format!("（候補: {}）", candidates.join(", ")));
        }
        message.into()
    })
}
fn directory(value: &str) -> Result<String> {
    if value.is_empty() || value.chars().any(char::is_control) || !Path::new(value).is_dir() {
        return Err(format!("ディレクトリが見つかりません: {value}").into());
    }
    Ok(std::path::absolute(value)?
        .into_os_string()
        .into_string()
        .map_err(|_| "パスの文字コードが不正です")?)
}
fn resolve(data: &Bookmarks, value: &str) -> Result<String> {
    if matches!(value, "." | "..") || value.contains(['/', '\\', ':']) {
        directory(value)
    } else {
        directory(&data[&required(data, value)?])
    }
}
fn insert(data: &mut Bookmarks, name: &str, path: String) -> Result<()> {
    if !valid(name) {
        return Err("登録名には文字・数字・_・- を使用してください".into());
    }
    if let Some(old) = key(data, name) {
        eprint!("{old} を上書きしますか？ [y/N] ");
        io::stderr().flush()?;
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        if !matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            return Err("変更を中止しました".into());
        }
        data.remove(&old);
    }
    data.insert(name.into(), path);
    Ok(())
}
fn explorer(data: &Bookmarks, value: Option<&str>) -> Result<Command> {
    let path = resolve(data, value.unwrap_or("."))?;
    let exe = PathBuf::from(env::var_os("SystemRoot").ok_or("SystemRoot が未設定です")?)
        .join("explorer.exe");
    let mut command = Command::new(exe);
    command
        .arg(path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    Ok(command)
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    let request = words.as_slice();
    match request {
        [] | ["help" | "-h" | "--help"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["version" | "-v" | "--version"] => {
            println!("Waymark {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => {}
    }
    let root = PathBuf::from(env::var_os("APPDATA").ok_or("APPDATA が未設定です")?).join("Waymark");
    if !root.is_absolute() {
        return Err("APPDATA が不正です".into());
    }
    fs::create_dir_all(&root)?;
    // 保存時に JSON 自体が置換されるので別ファイルをロックする。
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("bookmarks.lock"))?;
    lock.lock()?;
    let file = root.join("bookmarks.json");
    let mut data = if file.try_exists()? {
        store::read(&file)?
    } else {
        Bookmarks::new()
    };
    let message = match request {
        ["list" | "ls"] => {
            for (name, path) in data {
                println!("{name}\t{path}")
            }
            return Ok(());
        }
        ["show", name] => {
            println!("{}", data[&required(&data, name)?]);
            return Ok(());
        }
        ["cd" | "c", value] => {
            println!("{}", resolve(&data, value)?);
            return Ok(());
        }
        ["open" | "o"] | ["open" | "o", _] => {
            explorer(&data, words.get(1).copied())?.spawn()?;
            return Ok(());
        }
        ["add", name] | ["add", name, _] => {
            insert(
                &mut data,
                name,
                directory(words.get(2).copied().unwrap_or("."))?,
            )?;
            Some(format!("登録しました: {name}"))
        }
        ["remove" | "rm", name] => {
            let name = required(&data, name)?;
            data.remove(&name);
            Some(format!("削除しました: {name}"))
        }
        ["rename" | "mv", old, new] => {
            let old = required(&data, old)?;
            if !valid(new) || key(&data, new).is_some_and(|k| k != old) {
                return Err("変更先の名前が不正または登録済みです".into());
            }
            let path = data.remove(&old).unwrap();
            data.insert(new.to_string(), path);
            Some(format!("改名しました: {old} → {new}"))
        }
        ["edit", name, path] => {
            let name = required(&data, name)?;
            let target = directory(path)?;
            let message = format!("変更しました: {name} → {target}");
            data.insert(name, target);
            Some(message)
        }
        ["export", path] => return store::save(&std::path::absolute(path)?, &data, false),
        ["import", path] => {
            for (name, target) in store::read(Path::new(path))? {
                insert(&mut data, &name, directory(&target)?)?;
            }
            None
        }
        _ => return Err(format!("引数が不正です\n{HELP}").into()),
    };
    store::save(&file, &data, true)?;
    if let Some(message) = message {
        println!("{message}");
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Waymark: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explorer_arguments() {
        let mut data = Bookmarks::new();
        let here = env::current_dir().unwrap();
        let folder = tempfile::Builder::new()
            .prefix("日本 語 & [1]")
            .tempdir()
            .unwrap();
        data.insert("dev".into(), folder.path().to_str().unwrap().into());
        for (value, expected) in [
            (None, here.as_path()),
            (Some("Dev"), folder.path()),
            (folder.path().to_str(), folder.path()),
        ] {
            let command = explorer(&data, value).unwrap();
            assert!(Path::new(command.get_program()).ends_with("explorer.exe"));
            assert_eq!(
                command.get_args().collect::<Vec<_>>(),
                [expected.as_os_str()]
            );
        }
    }
}
