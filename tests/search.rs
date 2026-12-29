use crownline::{
    board::Position,
    eval::{Classical, Evaluator, features, linear},
    game::History,
    moves,
    search::{Config, Limits, Rules, analyze, minimax},
};
use std::{
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

#[test]
fn optimized_search_matches_independent_minimax() {
    let mut position = Position::start();
    for i in 0..60 {
        let history = History::new(position);
        for depth in 1..=3 {
            let expected = minimax(&history, &Classical, depth, Rules::House);
            for size in [0, 64, 32768] {
                let result = analyze(
                    &history,
                    &Classical,
                    Limits::fixed(depth, 2_000_000),
                    Config {
                        table_entries: size,
                        ..Config::default()
                    },
                );
                assert_eq!(result.abandoned, None);
                assert_eq!(
                    result.score,
                    Some(expected),
                    "{position} depth {depth} table {size}"
                );
                let mut replay = position;
                for turn in result.pv {
                    replay = replay.play(turn).unwrap();
                }
            }
        }
        let legal = moves::legal(position);
        position = if legal.is_empty() || i % 20 == 19 {
            Position::start()
        } else {
            position.play(legal[(i * 7 + 3) % legal.len()]).unwrap()
        };
    }
}

#[test]
fn fixed_node_runs_and_fallback_are_deterministic() {
    let history = History::new(Position::start());
    let a = analyze(
        &history,
        &Classical,
        Limits::fixed(25, 16_000),
        Config::default(),
    );
    let b = analyze(
        &history,
        &Classical,
        Limits::fixed(25, 16_000),
        Config::default(),
    );
    assert_eq!(a.nodes, 16_000);
    assert_eq!(a.best, b.best);
    assert_eq!(a.pv, b.pv);
    assert_eq!(a.score, b.score);
    assert_eq!(a.cutoffs, b.cutoffs);
    let result = analyze(
        &history,
        &Classical,
        Limits::fixed(25, 0),
        Config::default(),
    );
    assert!(moves::legal(history.current()).contains(&result.best.unwrap()));
    assert_eq!(result.score, None);
    assert_eq!(result.nodes, 0);
}

#[test]
fn cancellation_and_expired_deadlines_preserve_input() {
    let history = History::new(Position::start());
    let cancel = AtomicBool::new(true);
    let mut limits = Limits::fixed(25, u64::MAX);
    limits.cancel = Some(&cancel);
    let result = analyze(&history, &Classical, limits, Config::default());
    assert_eq!(result.stop, "cancelled");
    limits.cancel = None;
    limits.hard = Some(Instant::now());
    let result = analyze(&history, &Classical, limits, Config::default());
    assert_eq!(result.stop, "hard_deadline");
    limits.hard = Some(Instant::now() + Duration::from_millis(15));
    let start = Instant::now();
    let result = analyze(&history, &Classical, limits, Config::default());
    assert!(start.elapsed() < Duration::from_secs(1));
    assert_eq!(result.stop, "hard_deadline");
    assert_eq!(history.current(), Position::start());
}

#[test]
fn evaluation_reflection_and_terminal_precedence() {
    for fen in ["B:B9,10,K14:W21,22,K27", "W:B12:WK3", "B:BK1:W"] {
        let position: Position = fen.parse().unwrap();
        assert_eq!(features(position), features(position.flipped()));
        assert_eq!(
            Classical.evaluate(position),
            Classical.evaluate(position.flipped())
        );
    }
    struct Broken;
    impl Evaluator for Broken {
        fn evaluate(&self, _: Position) -> i32 {
            -1_000_000
        }
    }
    let terminal = History::new("B:BK1:W".parse().unwrap());
    let result = analyze(
        &terminal,
        &Broken,
        Limits::fixed(4, 1000),
        Config::default(),
    );
    assert_eq!(result.score, Some(30_000));
    assert_eq!(result.best, None);
}

#[test]
fn weighted_board_scores_clamp_after_exact_accumulation() {
    for fen in ["B:B9,10,11:W21", "W:B9,10,11:W21", "B:BK9,K10:WK21"] {
        let position: Position = fen.parse().unwrap();
        let fs = features(position);
        for weights in [[i32::MAX; 10], [i32::MIN; 10], [1; 10], [0; 10]] {
            let expected: i128 = fs
                .iter()
                .zip(weights)
                .map(|(&a, b)| i128::from(a) * i128::from(b))
                .sum();
            assert_eq!(
                linear(position, &weights),
                expected.clamp(-20_000, 20_000) as i32
            );
        }
    }
}

#[test]
fn root_tablebase_proof_respects_cancel_and_hard_limits() {
    use crownline::{search::analyze_with_table, tablebase};
    let dir = std::env::temp_dir().join(format!("crownline-search-limits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let table = tablebase::build(&dir, 2).unwrap();
    let config = Config {
        rules: Rules::Board,
        ..Config::default()
    };
    // Derive a genuine nonterminal root with an actual tablebase witness,
    // rather than assuming a hard-coded WDL or forging a shard.
    let position = (0..tablebase::slots(2))
        .filter_map(|i| tablebase::unrank(2, i))
        .find(|&p| {
            if p.elimination().is_some() || moves::legal(p).is_empty() || table.probe(p).is_none() {
                return false;
            }
            let result = analyze_with_table(
                &History::new(p),
                &Classical,
                Limits::fixed(1, 1000),
                config,
                Some(&table),
            );
            result.stop == "board_proof"
        })
        .expect("two-piece table must contain a nonterminal witnessed root");
    let history = History::new(position);
    let flag = AtomicBool::new(true);
    let mut limits = Limits::fixed(1, 1000);
    limits.cancel = Some(&flag);
    let cancelled = analyze_with_table(&history, &Classical, limits, config, Some(&table));
    limits.cancel = None;
    limits.hard = Some(Instant::now());
    let expired = analyze_with_table(&history, &Classical, limits, config, Some(&table));
    let zero = analyze_with_table(
        &history,
        &Classical,
        Limits::fixed(1, 0),
        config,
        Some(&table),
    );
    std::fs::remove_dir_all(&dir).unwrap();
    for (result, reason) in [
        (cancelled, "cancelled"),
        (expired, "hard_deadline"),
        (zero, "node_limit"),
    ] {
        assert_eq!(result.stop, reason);
        assert_eq!(result.score, None);
        assert_eq!(result.proof_hits, 0);
        assert_eq!(result.nodes, 0);
        assert!(moves::legal(position).contains(&result.best.unwrap()));
    }
    assert_eq!(history.current(), position);
}
