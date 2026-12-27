use crownline::abstract_repetition_study::{
    DetachedProof, StudyOutcome, StudyProofDocument, evaluate_study_history,
};
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn detached_full_and_compact_documents_replay_all_small_graphs() {
    for code in 0..512u16 {
        let graph = [
            (code & 7) as u8,
            ((code >> 3) & 7) as u8,
            ((code >> 6) & 7) as u8,
        ];
        for root in 0..3 {
            let expected = evaluate_study_history(&graph, &[root], 2, 100_000)
                .unwrap()
                .outcome;
            for compact in [false, true] {
                let proof = StudyProofDocument::build(&graph, &[root], 2, 100_000, compact)
                    .unwrap()
                    .unwrap();
                let parsed = StudyProofDocument::decode(&proof.encode()).unwrap();
                assert_eq!(parsed, proof);
                assert_eq!(Some(parsed.verify().unwrap()), expected);
                assert_eq!(
                    StudyProofDocument::build(&graph, &[root], 2, proof.node_count() - 1, compact)
                        .unwrap(),
                    None
                );
            }
        }
    }
}

#[test]
fn detached_document_rejects_forged_history_outcome_nodes_and_encoding() {
    for compact in [false, true] {
        let proof = StudyProofDocument::build(&[7, 1, 0], &[0, 0, 1], 2, 100_000, compact)
            .unwrap()
            .unwrap();
        assert_eq!(proof.verify(), Ok(StudyOutcome::Draw));
        let encoded = proof.encode();
        assert!(StudyProofDocument::decode(&(encoded.clone() + "\n")).is_err());
        assert!(
            StudyProofDocument::decode(&encoded.replacen("threshold=2", "threshold=02", 1))
                .is_err()
        );
        let forged =
            StudyProofDocument::decode(&encoded.replacen("history=0,0,1", "history=1", 1)).unwrap();
        assert!(forged.verify().is_err());
        let mut bad = proof.clone();
        let cert = match &mut bad.proof {
            DetachedProof::Full(cert) => cert,
            DetachedProof::Compact(cert) => &mut cert.0,
        };
        cert.nodes[cert.root].outcome = StudyOutcome::Win;
        assert!(
            StudyProofDocument::decode(&bad.encode())
                .unwrap()
                .verify()
                .is_err()
        );
        let mut bad = proof.clone();
        let cert = match &mut bad.proof {
            DetachedProof::Full(cert) => cert,
            DetachedProof::Compact(cert) => &mut cert.0,
        };
        cert.nodes.pop();
        assert!(bad.verify().is_err());
    }
}

#[test]
fn standalone_repetition_study_archive_replays_outside_checkout() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let area = std::env::temp_dir().join(format!(
        "crownline-study-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&area).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(area.clone());
    for archive in ["one.tar.gz", "two.tar.gz"] {
        assert!(
            Command::new("python3")
                .arg(root.join("tools/package_repetition_study.py"))
                .arg(area.join(archive))
                .current_dir(&area)
                .status()
                .unwrap()
                .success()
        );
    }
    assert_eq!(
        std::fs::read(area.join("one.tar.gz")).unwrap(),
        std::fs::read(area.join("two.tar.gz")).unwrap()
    );
    assert!(
        Command::new("python3")
            .args([
                "-c",
                "import tarfile; t=tarfile.open('one.tar.gz'); t.extractall(filter='data')",
            ])
            .current_dir(&area)
            .status()
            .unwrap()
            .success()
    );
    let binary = area.join("crownline-study");
    let compile = Command::new("rustc")
        .args([
            "--edition=2024",
            "-O",
            "study/crownline_repetition.rs",
            "-o",
        ])
        .arg(&binary)
        .current_dir(&area)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let verify = |data: &str| {
        let mut child = Command::new(&binary)
            .arg("verify")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .current_dir(&area)
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    for mode in ["full", "compact"] {
        let built = Command::new(&binary)
            .args(["build", mode, "7,7,7", "0", "3", "1000"])
            .current_dir(&area)
            .output()
            .unwrap();
        assert!(built.status.success());
        let proof = String::from_utf8(built.stdout).unwrap();
        let res = verify(&proof);
        assert!(res.status.success());
        assert!(String::from_utf8_lossy(&res.stdout).contains("outcome=draw"));
        assert!(
            !verify(&proof.replacen("threshold=3", "threshold=2", 1))
                .status
                .success()
        );
        let unknown = Command::new(&binary)
            .args(["build", mode, "7,7,7", "0", "3", "1"])
            .current_dir(&area)
            .output()
            .unwrap();
        assert!(!unknown.status.success());
        assert!(unknown.stdout.is_empty());
        assert!(String::from_utf8_lossy(&unknown.stderr).contains("unknown"));
    }
    let orbit = Command::new(&binary)
        .args(["orbit", "7,7,7", "0,1,2", "2", "1000"])
        .current_dir(&area)
        .output()
        .unwrap();
    assert!(orbit.status.success());
    assert!(
        String::from_utf8_lossy(&orbit.stdout)
            .contains("automorphisms=6 orbit-size=6 representative=[2, 1, 0]")
    );
}
