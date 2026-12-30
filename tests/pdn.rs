use crownline::pdn::{Annotation, export, import};

#[test]
fn full_route_annotations_and_nested_variations_replay() {
    let text = r#"[GameType "21"]
[Event "branch \"study\""]
[Unknown "東京"]
{opening note} 1.9 -13! (1.10-14 {branch} 1...22-17 (1...21-17)) 1...21-17 *"#;
    let record = import(text, false).unwrap();
    assert_eq!(record.line.plies.len(), 2);
    let Annotation::Variation(branch) = &record.line.plies[0].annotations[1] else {
        panic!("missing branch")
    };
    assert_eq!(branch.plies[1].turn.to_string(), "22-17");
    assert_eq!(branch.plies[1].annotations.len(), 1);
    let canonical = export(&record);
    assert!(canonical.contains("東京"));
    assert_eq!(export(&import(&canonical, false).unwrap()), canonical);
}

#[test]
fn diagnostic_partial_and_ambiguous() {
    for (input, message) in [
        ("1.9-13", "truncated"),
        ("[Event \"x\"][Event \"y\"] *", "repeated"),
        ("[GameType \"21,B,8,8,A1,0\"] *", "unsupported"),
        ("1.9-13 2...21-17 *", "move number"),
        ("1.9-13 (1.10-14 *", "unexpected"),
        ("[FEN \"B:BK14:W10,11,18,19\"] 1.14x14 *", "ambiguous"),
    ] {
        assert!(
            import(input, false)
                .err()
                .unwrap()
                .message
                .contains(message),
            "{input}"
        );
    }
    let partial = import("1.9-13 21-17 2. {unterminated", true).unwrap();
    assert_eq!(partial.line.plies.len(), 2);
    assert!(partial.diagnostic.is_some());
    assert_eq!(partial.result, "*");
}

#[test]
fn archive_boundaries_follow_tokens_and_keep_comment_text() {
    let archive = r#"[Event "game [Event inside text]"] {fake result 1-0}
1.9-13 (1.10-14) 21-17 1/2-1/2 {trailing [Event "fake"]}
[Event "second"] 1.11-15 22-18 1-1
"#;
    let spans = crownline::pdn::archive_ranges(archive).unwrap();
    assert_eq!(spans.len(), 2);
    let first = import(&archive[spans[0].clone()], false).unwrap();
    let second = import(&archive[spans[1].clone()], false).unwrap();
    assert_eq!(first.line.plies.len(), 2);
    assert_eq!(second.result, "1-1");
    assert!(export(&first).contains("trailing [Event"));
    assert!(crownline::pdn::archive_ranges("   ").is_err());
    assert!(crownline::pdn::archive_ranges("1.9-13 ) *").is_err());
    assert!(import(&archive[spans[0].start..spans[1].end], false).is_err());
}

#[test]
fn legacy_dash_captures_require_the_declared_dialect() {
    let body = "[FEN \"B:BK14:W10,11,18,19\"] 1.14-7-16-23-14 1-0";
    assert!(import(body, false).is_err());
    let text = format!("[CaptureNotation \"LegacyDash\"][ResultOrder \"BlackFirst\"]{body}");
    let record = import(&text, false).unwrap();
    assert_eq!(record.line.plies[0].turn.to_string(), "14x7x16x23x14");
    assert_eq!(
        export(&import(&export(&record), false).unwrap()),
        export(&record)
    );
    let ambiguous = "[CaptureNotation \"LegacyDash\"][FEN \"B:BK14:W10,11,18,19\"] 14-14 *";
    assert!(
        import(ambiguous, false)
            .err()
            .unwrap()
            .message
            .contains("ambiguous")
    );
}

#[test]
fn international_result_codes_check_terminal_winner() {
    for (order, result) in [("BlackFirst", "2-0"), ("WhiteFirst", "0-2")] {
        let text = format!("[ResultOrder \"{order}\"][FEN \"B:BK14:W18\"] 14x23 {result}");
        let record = import(&text, false).unwrap();
        assert_eq!(record.result, result);
        assert_eq!(import(&export(&record), false).unwrap().result, result);
    }
    let draw = "[ResultOrder \"BlackFirst\"][FEN \"B:BK14:W18\"] 14x23 1-1";
    assert!(
        import(draw, false)
            .err()
            .unwrap()
            .message
            .contains("result conflicts")
    );
}

#[test]
fn known_tags_are_case_insensitive() {
    // Lowercase spellings of semantic tags must be validated and applied,
    // not passed through as unknown tags.
    for (input, message) in [
        ("[result \"junk\"] 1.9-13 *", "unsupported Result"),
        ("[gametype \"25\"] *", "unsupported GameType"),
        ("[resultorder \"Sideways\"] *", "unsupported ResultOrder"),
        (
            "[capturenotation \"Other\"] *",
            "unsupported CaptureNotation",
        ),
        ("[Result \"*\"][result \"*\"] *", "repeated"),
    ] {
        let message_found = import(input, false).err().map(|e| e.message);
        assert!(
            message_found
                .as_deref()
                .is_some_and(|m| m.contains(message)),
            "{input}: {message_found:?}"
        );
    }
    let record = import("[fen \"W:W18:BK14\"] 1...18x9 *", false).unwrap();
    assert_eq!(
        record.start,
        "W:W18:BK14".parse::<crownline::board::Position>().unwrap()
    );
    let canonical = export(&record);
    assert_eq!(canonical.matches("FEN").count(), 1, "{canonical}");
    assert!(!canonical.contains("[fen "), "{canonical}");
    assert_eq!(export(&import(&canonical, false).unwrap()), canonical);
}

#[test]
fn archive_ranges_reject_incomplete_final_record() {
    for text in [
        "1.9-13",
        "1.9-13 (1.10-14",
        "1.9-13 * 1.11-15",
        "{comment only}",
    ] {
        assert!(crownline::pdn::archive_ranges(text).is_err(), "{text}");
    }
    let valid = "1.9-13 * {trailing comment}";
    let ranges = crownline::pdn::archive_ranges(valid).unwrap();
    assert_eq!(ranges, vec![0..valid.len()]);
}

#[test]
fn semicolon_comments_respect_all_physical_line_endings() {
    let canonical = export(&import("1.9-13 ;note\n21-17 *", false).unwrap());
    for newline in ["\n", "\r\n", "\r"] {
        let input = format!("1.9-13 ;note{newline}21-17 *");
        let record = import(&input, false).unwrap();
        assert_eq!(record.line.plies.len(), 2, "{newline:?}");
        assert_eq!(export(&record), canonical, "{newline:?}");
        let archive = format!("{input}{newline}[Event \"second\"] 1.11-15 22-18 *");
        let ranges = crownline::pdn::archive_ranges(&archive).unwrap();
        assert_eq!(ranges.len(), 2, "{newline:?}");
        for range in ranges {
            assert_eq!(import(&archive[range], false).unwrap().line.plies.len(), 2);
        }
    }
}

#[test]
fn completed_records_agree_with_terminal_board_and_import() {
    let start = "B:BK14:W18".parse::<crownline::board::Position>().unwrap();
    let turn = crownline::board::resolve_turn(start, "14x23").unwrap();
    for result in ["1-0", "2-0", "1-1", "1/2-1/2"] {
        let error = crownline::pdn::completed(start, [turn], result)
            .err()
            .expect("terminal result must agree with the played game");
        assert!(error.contains("result conflicts"), "{result}: {error}");
    }
    for result in ["0-1", "0-2", "*", "0-0"] {
        let record = crownline::pdn::completed(start, [turn], result).unwrap();
        let imported = import(&export(&record), false).unwrap();
        assert_eq!(imported.result, result);
    }

    // A recorded decision such as resignation can end a nonterminal board.
    let initial = crownline::board::Position::start();
    let record = crownline::pdn::completed(initial, [], "1-0").unwrap();
    assert_eq!(import(&export(&record), false).unwrap().result, "1-0");
}
