use crownline::abstract_repetition_study::{StudyError, StudyOutcome, evaluate_study_history};

// Independent literal complete-path tree with no memoization, no visit-count
// representation and no unobserved suffix assumptions.
fn oracle(graph: &[u8], path: &mut Vec<usize>, threshold: usize) -> StudyOutcome {
    let current = *path.last().unwrap();
    if graph[current] == 0 {
        return StudyOutcome::Loss;
    }
    let side = (path.len() - 1) % 2;
    if path
        .iter()
        .enumerate()
        .filter(|&(i, v)| i % 2 == side && *v == current)
        .count()
        >= threshold
    {
        return StudyOutcome::Draw;
    }
    let mut outcomes = Vec::new();
    for vertex in 0..graph.len() {
        if graph[current] & (1u8 << vertex) != 0 {
            path.push(vertex);
            let value = match oracle(graph, path, threshold) {
                StudyOutcome::Loss => StudyOutcome::Win,
                StudyOutcome::Draw => StudyOutcome::Draw,
                StudyOutcome::Win => StudyOutcome::Loss,
            };
            path.pop();
            outcomes.push(value);
        }
    }
    *outcomes.iter().max().unwrap()
}

#[test]
fn every_three_label_graph_matches_independent_literal_game_tree() {
    let mut checked = 0;
    for code in 0..512u16 {
        let graph = [
            (code & 7) as u8,
            ((code >> 3) & 7) as u8,
            ((code >> 6) & 7) as u8,
        ];
        for root in 0..3 {
            let expected = oracle(&graph, &mut vec![root], 2);
            let actual = evaluate_study_history(&graph, &[root], 2, 100_000).unwrap();
            assert_eq!(
                actual.outcome,
                Some(expected),
                "graph={graph:?} root={root}"
            );
            checked += 1;
            if actual.expanded_states > 0 {
                let exact =
                    evaluate_study_history(&graph, &[root], 2, actual.expanded_states).unwrap();
                assert_eq!(actual, exact);
                let limited =
                    evaluate_study_history(&graph, &[root], 2, actual.expanded_states - 1).unwrap();
                assert_eq!(limited.outcome, None);
            }
        }
    }
    assert_eq!(checked, 1536);
}

#[test]
fn same_label_and_turn_can_have_distinct_values_after_history() {
    let graph = [7, 1, 0];
    let fresh = evaluate_study_history(&graph, &[1], 2, 1000).unwrap();
    let prior = evaluate_study_history(&graph, &[0, 0, 1], 2, 1000).unwrap();
    assert_eq!(fresh.outcome, Some(StudyOutcome::Loss));
    assert_eq!(prior.outcome, Some(StudyOutcome::Draw));
    assert_eq!(Some(oracle(&graph, &mut vec![0, 0, 1], 2)), prior.outcome);
    for limit in [2, 3] {
        let cycle = evaluate_study_history(&[2, 1], &[0], limit, 100).unwrap();
        assert_eq!(cycle.outcome, Some(StudyOutcome::Draw));
    }
    assert_eq!(
        evaluate_study_history(&[1], &[0, 0, 0, 0], 2, 50),
        Err(StudyError::History)
    );
    assert_eq!(
        evaluate_study_history(&[2, 0], &[0, 0], 2, 50),
        Err(StudyError::History)
    );
    assert_eq!(
        evaluate_study_history(&[4, 0], &[0], 2, 50),
        Err(StudyError::Graph)
    );
    assert_eq!(
        evaluate_study_history(&[0], &[0], 1, 50),
        Err(StudyError::Threshold)
    );
}
