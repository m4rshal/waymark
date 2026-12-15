use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
use tempfile::TempDir;

fn cli(dir: &TempDir) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_waymark"));
    cmd.env("APPDATA", dir.path()).current_dir(dir.path());
    cmd
}
fn run(dir: &TempDir, args: &[&str], ok: bool) -> String {
    let out = cli(dir).args(args).output().unwrap();
    assert_eq!(out.status.success(), ok, "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().into()
}
#[test]
fn information_flags() {
    let d = TempDir::new().unwrap();
    for [cmd, short, long] in [["help", "-h", "--help"], ["version", "-v", "--version"]] {
        let expected = run(&d, &[cmd], true);
        assert!(!expected.is_empty());
        for flag in [short, long] {
            let out = cli(&d).arg(flag).output().unwrap();
            assert_eq!(out.status.code(), Some(0));
            assert!(out.stderr.is_empty());
            assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected);
            run(&d, &[flag, "extra"], false);
        }
    }
}
#[test]
fn change_messages() {
    let d = TempDir::new().unwrap();
    assert_eq!(run(&d, &["add", "dev"], true), "登録しました: dev");
    assert!(run(&d, &["add", "dev"], false).is_empty());
    assert_eq!(
        run(&d, &["rename", "dev", "work"], true),
        "改名しました: dev → work"
    );
    assert_eq!(
        run(&d, &["edit", "work", "."], true),
        format!("変更しました: work → {}", d.path().display())
    );
    assert_eq!(run(&d, &["remove", "work"], true), "削除しました: work");
}
#[test]
fn suggestions_never_resolve() {
    let d = TempDir::new().unwrap();
    run(&d, &["add", "Work"], true);
    for (name, expected) in [
        ("wrok", true),
        ("WOR", true),
        ("workk", true),
        ("worm", true),
        ("wo", false),
        ("warp", false),
        ("unrelated", false),
    ] {
        let out = cli(&d).args(["cd", name]).output().unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("未登録"));
        assert_eq!(error.contains("候補: Work"), expected, "{name}");
    }
    run(&d, &["rm", "wrok"], false);
    run(&d, &["show", "Work"], true);
}
#[test]
fn resolution() {
    let d = TempDir::new().unwrap();
    fs::create_dir(d.path().join("dev")).unwrap();
    run(&d, &["add", "Dev"], true);
    assert_eq!(run(&d, &["cd", "dev"], true), d.path().to_str().unwrap());
    assert_eq!(
        run(&d, &["c", r".\dev"], true),
        d.path().join("dev").to_str().unwrap()
    );
    run(&d, &["add", "missing", "missing"], false);
    run(&d, &["rename", "Dev", "bad/name"], false);
    run(&d, &["add", "other", "dev"], true);
    run(&d, &["mv", "dev", "OTHER"], false);
    fs::remove_dir(d.path().join("dev")).unwrap();
    run(&d, &["cd", "other"], false);
    run(&d, &["o", "other"], false);
    run(&d, &["show", "other"], true);
}
#[test]
fn overwrite() {
    let d = TempDir::new().unwrap();
    fs::create_dir(d.path().join("new")).unwrap();
    run(&d, &["add", "x"], true);
    run(&d, &["add", "X", "new"], false);
    assert_eq!(run(&d, &["show", "x"], true), d.path().to_str().unwrap());
    let mut child = cli(&d)
        .args(["add", "X", "new"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert!(run(&d, &["show", "x"], true).ends_with("new"));
}
#[test]
fn corrupt() {
    let d = TempDir::new().unwrap();
    run(&d, &["add", "x"], true);
    let file = d.path().join("Waymark/bookmarks.json");
    for json in [
        "{",
        "[]",
        "{}x",
        r#"{"x":3}"#,
        r#"{"x":"relative"}"#,
        r#"{"x":"C:\\","X":"C:\\"}"#,
        r#"{"x":"C:\\","x":"C:\\"}"#,
    ] {
        fs::write(&file, json).unwrap();
        run(&d, &["add", "y"], false);
        assert_eq!(fs::read_to_string(&file).unwrap(), json);
    }
    fs::write(file, "\u{feff}{\"共有\":\"\\\\\\\\server\\\\share\"}").unwrap();
    assert_eq!(run(&d, &["show", "共有"], true), r"\\server\share");
}
#[test]
fn parallel_writes() {
    let d = TempDir::new().unwrap();
    let children: Vec<_> = (0..16)
        .map(|i| cli(&d).args(["add", &format!("name{i}")]).spawn().unwrap())
        .collect();
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    assert_eq!(run(&d, &["list"], true).lines().count(), 16);
}
#[test]
fn import_transaction() {
    let d = TempDir::new().unwrap();
    run(&d, &["add", "a"], true);
    run(&d, &["add", "z"], true);
    run(&d, &["export", "copy.json"], true);
    run(&d, &["rm", "a"], true);
    run(&d, &["export", "copy.json"], false);
    run(&d, &["import", "copy.json"], false);
    run(&d, &["show", "a"], false);
}
