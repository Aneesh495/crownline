use std::process::Command;

fn crownline(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_crownline"))
        .args(args)
        .output()
        .expect("run crownline")
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crownline-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn extra_arguments_are_rejected_before_any_work() {
    let dir = scratch("solve");
    let output = crownline(&["solve", dir.to_str().unwrap(), "1", "extra"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected extra argument"));
    assert!(
        !dir.exists(),
        "solve wrote {dir:?} before rejecting its arguments"
    );

    let output = crownline(&["legal", "B:W18:BK14", "extra"]);
    assert!(!output.status.success());
    assert!(
        output.stdout.is_empty(),
        "legal printed moves before rejecting its arguments"
    );

    let output = crownline(&["wire", "table", "extra"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected extra argument"));
}

#[test]
fn pdn_rejects_an_unknown_option_instead_of_ignoring_it() {
    let dir = scratch("pdn");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("game.pdn");
    std::fs::write(&file, "1.9-13 21-17 2. {unterminated").unwrap();
    let path = file.to_str().unwrap();

    let output = crownline(&["pdn", path, "--partail"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--partial"));

    let output = crownline(&["pdn", path, "--partial"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
