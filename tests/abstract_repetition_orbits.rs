use crownline::abstract_repetition_study::{
    HistoryOrbitCertificate, StudyOutcome, evaluate_study_history,
};
use std::collections::BTreeSet;

#[test]
fn canonical_history_orbits_match_all_three_vertex_automorphism_controls() {
    let mut group_counts = [0usize; 7];
    let mut total_classes = 0;
    let mut reduced_graphs = 0;
    for code in 0..512u16 {
        let graph = [
            (code & 7) as u8,
            ((code >> 3) & 7) as u8,
            ((code >> 6) & 7) as u8,
        ];
        let mut distinct = BTreeSet::new();
        let mut group = 0;
        for root in 0..3 {
            let proof = HistoryOrbitCertificate::build(&graph, &[root], 2, 1000)
                .unwrap()
                .unwrap();
            assert_eq!(
                Some(proof.verify().unwrap()),
                evaluate_study_history(&graph, &[root], 2, 1000)
                    .unwrap()
                    .outcome
            );
            distinct.insert(proof.canonical);
            group = proof.automorphisms;
        }
        group_counts[group] += 1;
        total_classes += distinct.len();
        if distinct.len() < 3 {
            reduced_graphs += 1;
        }
    }
    assert_eq!(group_counts, [0, 420, 84, 4, 0, 0, 4]);
    assert_eq!(total_classes, 1436);
    assert_eq!(reduced_graphs, 92);
}

#[test]
fn history_orbit_certificates_reject_nonautomorphisms_and_false_claims() {
    let graph = [7, 7, 7];
    let proof = HistoryOrbitCertificate::build(&graph, &[0, 1, 2], 2, 1000)
        .unwrap()
        .unwrap();
    assert_eq!(proof.automorphisms, 6);
    assert_eq!(proof.orbit_size, 6);
    assert_eq!(proof.permutation, vec![2, 1, 0]);
    assert_eq!(proof.representative.history, vec![2, 1, 0]);
    assert_eq!(proof.verify(), Ok(StudyOutcome::Draw));
    let equivalent = HistoryOrbitCertificate::build(&graph, &[2, 1, 0], 2, 1000)
        .unwrap()
        .unwrap();
    assert_eq!(proof.canonical, equivalent.canonical);
    assert_eq!(equivalent.verify(), Ok(StudyOutcome::Draw));
    let mut bad = proof.clone();
    bad.orbit_size -= 1;
    assert!(bad.verify().is_err());
    let mut bad = proof.clone();
    bad.permutation = vec![0, 0, 1];
    assert!(bad.verify().is_err());
    let mut bad = proof.clone();
    bad.canonical.counts[0] += 1;
    assert!(bad.verify().is_err());
    let mut bad = proof.clone();
    bad.representative.history = vec![0, 1, 2];
    assert!(bad.verify().is_err());
    let asymmetric = HistoryOrbitCertificate::build(&[7, 1, 0], &[1], 2, 1000)
        .unwrap()
        .unwrap();
    assert_eq!(asymmetric.automorphisms, 1);
    assert_eq!(asymmetric.verify(), Ok(StudyOutcome::Loss));
    assert_eq!(
        HistoryOrbitCertificate::build(&graph, &[0, 1, 2], 2, 0).unwrap(),
        None
    );
}
