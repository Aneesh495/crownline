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

#[test]
fn help_flags_print_usage_and_exit_zero() {
    for args in [&["--help"][..], &["-h"][..], &["help"][..]] {
        let output = crownline(args);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{args:?} exited {:?}",
            output.status.code()
        );
        assert!(
            stdout.contains("usage: crownline COMMAND [ARGS]"),
            "{args:?}: {stdout}"
        );
        assert!(
            stdout.contains("commands: perft, legal"),
            "{args:?}: {stdout}"
        );
    }

    for (command, usage) in [
        ("perft", "usage: crownline perft DEPTH [FEN]"),
        ("legal", "usage: crownline legal [FEN]"),
        ("solve", "usage: crownline solve DIRECTORY COUNT"),
        ("pdn", "usage: crownline pdn INPUT [--partial]"),
        ("witness", "usage: crownline witness TABLE FEN"),
    ] {
        let output = crownline(&[command, "--help"]);
        assert!(output.status.success(), "{command} --help failed");
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), usage);
    }
}

#[test]
fn missing_command_still_fails_with_the_command_list() {
    let output = crownline(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("crownline: commands:"));
}

#[test]
fn lab_help_succeeds_without_running_a_campaign() {
    for flag in ["help", "-h", "--help"] {
        let output = Command::new(env!("CARGO_BIN_EXE_crownline-lab"))
            .arg(flag)
            .output()
            .expect("run crownline-lab");
        assert!(output.status.success(), "{flag}: {:?}", output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.starts_with("usage: crownline-lab"));
        assert!(stdout.contains("verify-reference ENGINE DIR"));
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn successor_groups_preserve_distinct_capture_paths() {
    let output = crownline(&[
        "successor-groups",
        "B:BK15:WK2,K9,K10,K17,K18,K27,K28,K31",
    ]);
    assert!(output.status.success(), "{:?}", output.stderr);
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["legal_turns"], 2);
    assert_eq!(json["unique_successors"], 1);
    assert_eq!(json["groups"][0]["successor"], "W:BK15:WK2,K27,K28,K31");
    assert_eq!(
        json["groups"][0]["turns"],
        serde_json::json!(["15x22x13x6x15", "15x6x13x22x15"])
    );
    let start = crownline(&["successor-groups"]);
    assert!(start.status.success());
    let json: serde_json::Value = serde_json::from_slice(&start.stdout).unwrap();
    assert_eq!(json["legal_turns"], 7);
    assert_eq!(json["unique_successors"], 7);
    let terminal = crownline(&["successor-groups", "W:BK15:W"]);
    assert!(terminal.status.success());
    let json: serde_json::Value = serde_json::from_slice(&terminal.stdout).unwrap();
    assert_eq!(json["legal_turns"], 0);
    assert_eq!(json["groups"], serde_json::json!([]));
    for args in [
        &["successor-groups", "bad"][..],
        &["successor-groups", "B:BK15:W", "extra"][..],
    ] {
        assert!(!crownline(args).status.success());
    }
}

#[test]
fn successor_groups_partition_every_legal_turn_exactly_once() {
    use crownline::{board::Position, moves};
    let mut position = Position::start();
    for i in 0..80 {
        let legal = moves::legal(position);
        let report = moves::successor_groups(position);
        let mut observed = report
            .groups
            .iter()
            .flat_map(|group| {
                group
                    .turns
                    .iter()
                    .map(|turn| (turn.clone(), group.successor.clone()))
            })
            .collect::<Vec<_>>();
        let mut expected = legal
            .iter()
            .map(|&turn| (turn.to_string(), position.play(turn).unwrap().to_string()))
            .collect::<Vec<_>>();
        observed.sort();
        expected.sort();
        assert_eq!(observed, expected);
        assert_eq!(report.legal_turns, legal.len());
        assert_eq!(
            report.unique_successors,
            expected
                .iter()
                .map(|(_, fen)| fen)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        );
        position = if legal.is_empty() || i % 20 == 19 {
            Position::start()
        } else {
            position.play(legal[(i * 7 + 3) % legal.len()]).unwrap()
        };
    }
}
