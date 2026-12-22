use super::*;

fn ok(args: &[&str]) -> (Mode, Options) {
    parse(std::iter::once("pulse").chain(args.iter().copied())).expect("valid arguments")
}

fn code(args: &[&str]) -> Exit {
    parse(std::iter::once("pulse").chain(args.iter().copied())).expect_err("must be refused")
}

#[test]
fn defaults_match_the_contract() {
    let (mode, o) = ok(&[]);
    assert_eq!(mode, Mode::Window);
    assert_eq!(o.interval, Duration::from_secs(1));
    assert_eq!(o.theme, None);
    assert!(!o.read_only && !o.no_state && !o.reduce_motion && !o.debug);
}

#[test]
fn flags_work_before_and_after_the_tui_subcommand() {
    let want = |mode: Mode, o: &Options| {
        assert_eq!(
            mode,
            Mode::Tui {
                graphics: Some(Graphics::Sixel)
            }
        );
        assert_eq!(o.theme, Some(ThemeChoice::Light));
        assert_eq!(o.interval, Duration::from_millis(2500));
        assert!(o.read_only && o.no_state && o.reduce_motion && o.debug);
    };
    let (m, o) = ok(&[
        "--theme",
        "light",
        "--interval",
        "2.5",
        "--read-only",
        "--no-state",
        "--reduce-motion",
        "--debug",
        "tui",
        "--graphics",
        "sixel",
    ]);
    want(m, &o);
    let (m, o) = ok(&[
        "tui",
        "--graphics",
        "sixel",
        "--theme",
        "light",
        "--interval",
        "2.5",
        "--read-only",
        "--no-state",
        "--reduce-motion",
        "--debug",
    ]);
    want(m, &o);
}

#[test]
fn bad_values_are_usage_errors_with_code_64() {
    for bad in [
        &["--interval", "0.4"][..],
        &["--interval", "5.1"],
        &["--interval", "fast"],
        &["--theme", "blue"],
        &["--bogus"],
        &["--graphics", "kitty"],
        &["tui", "--graphics", "png"],
        &["tui", "extra"],
    ] {
        assert_eq!(code(bad), Exit::Usage, "{bad:?}");
    }
    assert!(
        parse(["pulse", "--interval", "0.5"]).is_ok()
            && parse(["pulse", "--interval", "5"]).is_ok()
    );
}

#[test]
fn help_and_version_exit_zero() {
    assert_eq!(code(&["--help"]), Exit::Ok);
    assert_eq!(code(&["--version"]), Exit::Ok);
    assert_eq!(code(&["tui", "--help"]), Exit::Ok);
}

#[cfg(feature = "explain")]
#[test]
fn explain_takes_its_own_flags_and_keeps_the_global_ones() {
    let (mode, o) = ok(&[
        "explain",
        "--window",
        "10",
        "--dry-run",
        "--read-only",
        "-y",
    ]);
    let Mode::Explain(a) = mode else {
        panic!("not explain")
    };
    assert_eq!(
        (a.window, a.dry_run, a.yes, a.show_prompt),
        (10, true, true, false)
    );
    assert!(o.read_only);
    assert_eq!(ok(&["explain"]).0, Mode::Explain(a_default()));
    for bad in ["3", "31", "x"] {
        assert_eq!(code(&["explain", "--window", bad]), Exit::Usage, "{bad}");
    }
}

#[cfg(feature = "explain")]
fn a_default() -> crate::explain::Args {
    let Mode::Explain(a) = ok(&["explain", "--window", "6"]).0 else {
        panic!("not explain")
    };
    a
}

#[cfg(not(feature = "explain"))]
#[test]
fn explain_is_a_usage_error_when_it_is_not_built_in() {
    assert_eq!(code(&["explain"]), Exit::Usage);
    assert_eq!(code(&["explain", "--dry-run"]), Exit::Usage);
}
