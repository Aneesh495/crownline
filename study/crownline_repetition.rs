//! Standalone offline CLI for the fictional finite graph-game study.
#[allow(dead_code)]
#[path = "../src/abstract_repetition_study.rs"]
mod study;

use std::io::{Read, Write};
use study::{HistoryOrbitCertificate, StudyOutcome, StudyProofDocument, MAX_DOCUMENT_BYTES};

fn list<T: std::str::FromStr>(input: &str, limit: usize) -> Result<Vec<T>, String> {
    let mut out = Vec::new();
    for token in input.split(',') {
        if out.len() == limit {
            return Err("list too long".into());
        }
        out.push(token.parse().map_err(|_| "invalid list item")?);
    }
    Ok(out)
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, mode, graph, history, threshold, budget] if cmd == "build" => {
            let compact = match mode.as_str() {
                "full" => false,
                "compact" => true,
                _ => return Err("expected full or compact proof mode".into()),
            };
            let graph = list::<u8>(graph, 6)?;
            let history = list::<usize>(history, 25)?;
            let threshold = threshold.parse::<u8>().map_err(|_| "invalid threshold")?;
            let budget = budget.parse::<usize>().map_err(|_| "invalid budget")?;
            let proof = StudyProofDocument::build(&graph, &history, threshold, budget, compact)
                .map_err(|e| format!("{e:?}"))?
                .ok_or_else(|| "unknown: node budget exhausted".to_string())?;
            proof.verify().map_err(|e| format!("{e:?}"))?;
            std::io::stdout()
                .write_all(proof.encode().as_bytes())
                .map_err(|e| e.to_string())?;
        }
        [cmd, graph, history, threshold, budget] if cmd == "orbit" => {
            let graph = list::<u8>(graph, 6)?;
            let history = list::<usize>(history, 25)?;
            let threshold = threshold.parse::<u8>().map_err(|_| "invalid threshold")?;
            let budget = budget.parse::<usize>().map_err(|_| "invalid budget")?;
            let orbit = HistoryOrbitCertificate::build(&graph, &history, threshold, budget)
                .map_err(|e| format!("{e:?}"))?
                .ok_or_else(|| "unknown: node budget exhausted".to_string())?;
            let result = orbit.verify().map_err(|e| format!("{e:?}"))?;
            println!(
                "verified outcome={result:?} automorphisms={} orbit-size={} representative={:?}",
                orbit.automorphisms, orbit.orbit_size, orbit.representative.history
            );
        }
        [cmd] if cmd == "verify" => {
            let mut input = String::new();
            std::io::stdin()
                .take((MAX_DOCUMENT_BYTES + 1) as u64)
                .read_to_string(&mut input)
                .map_err(|e| e.to_string())?;
            let proof = StudyProofDocument::decode(&input).map_err(|e| format!("{e:?}"))?;
            let value = proof.verify().map_err(|e| format!("{e:?}"))?;
            println!(
                "verified outcome={} nodes={}",
                match value {
                    StudyOutcome::Loss => "loss",
                    StudyOutcome::Draw => "draw",
                    StudyOutcome::Win => "win",
                },
                proof.node_count()
            );
        }
        _ => {
            return Err(
                "usage: crownline-study build full|compact GRAPH HISTORY THRESHOLD BUDGET | orbit GRAPH HISTORY THRESHOLD BUDGET | verify < proof".into(),
            )
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("study: {error}");
        std::process::exit(2);
    }
}
