use super::*;

#[test]
fn a_line_is_prefix_event_then_key_value_pairs() {
    assert_eq!(
        line("backend", &[("name", &"wayland")]),
        "pulse: debug backend name=wayland"
    );
    assert_eq!(
        line("frames", &[("drawn", &12), ("p99_ms", &fixed(16.666, 1))]),
        "pulse: debug frames drawn=12 p99_ms=16.7"
    );
}

#[test]
fn a_value_with_spaces_or_quotes_is_quoted_so_a_line_still_splits_on_spaces() {
    assert_eq!(
        line(
            "state",
            &[("notice", &"ui.toml is not valid, using defaults")]
        ),
        r#"pulse: debug state notice="ui.toml is not valid, using defaults""#
    );
    assert_eq!(
        line("x", &[("v", &r#"say "hi""#), ("e", &"")]),
        r#"pulse: debug x v="say \"hi\"" e="""#
    );
}

#[test]
fn a_line_is_always_one_line() {
    let l = line("save-failed", &[("error", &"disk\nfull")]);
    assert!(!l.contains('\n'), "{l:?}");
    assert!(l.contains(r#"error="disk\nfull""#), "{l:?}");
}

#[test]
fn parse_reads_back_what_line_wrote() {
    let l = line("detect", &[("protocol", &"kitty"), ("note", &"a b")]);
    let (event, fields) = parse(&l).expect("a pulse debug line");
    assert_eq!(event, "detect");
    assert_eq!(
        fields,
        vec![
            ("protocol".into(), "kitty".into()),
            ("note".into(), "a b".into())
        ]
    );
    assert!(parse("pulse: cannot save ui.toml").is_none());
}
