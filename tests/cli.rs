use browser_layout::Snapshot;
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_layout"))
}
#[test]
fn self_test() {
    let output = command().arg("--self-test").output().unwrap();
    assert!(output.status.success(), "{:?}", output);
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("All 12 checks passed.")
    );
}
#[test]
fn stdin_json() {
    let mut child = command()
        .args([
            "-", "--width", "512", "--height", "380", "--hit", "20", "20",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"<!doctype html><div id=x>Body</div>")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success());
    let s: Snapshot = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(s.view.width, 512);
    assert!(s.by_id("x").is_some());
    assert!(String::from_utf8(o.stderr).unwrap().contains("Hit"));
}
#[test]
fn output_and_overwrite() {
    let dir = std::env::temp_dir().join(format!("browser-layout-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let map = dir.join("page.svg");
    let cmd = || {
        command()
            .args(["--request", "examples/styled.json", "--svg"])
            .arg(&map)
            .output()
            .unwrap()
    };
    assert!(cmd().status.success());
    let text = fs::read_to_string(&map).unwrap();
    assert!(text.starts_with("<svg") && text.contains("#photo"));
    assert!(!cmd().status.success());
    assert_eq!(text, fs::read_to_string(&map).unwrap());
    fs::remove_file(map).unwrap();
    fs::remove_dir(dir).unwrap();
}
#[test]
fn errors() {
    for flags in [
        &["--width", "abc", "--demo"][..],
        &["--width", "0", "--demo"],
        &["--bad"],
        &["--demo", "--demo"],
        &["--height"],
        &["--demo", "--scroll-y", "NaN"],
    ] {
        let o = command().args(flags).output().unwrap();
        assert!(!o.status.success());
        assert!(o.stdout.is_empty());
        assert!(!o.stderr.is_empty());
    }
}
