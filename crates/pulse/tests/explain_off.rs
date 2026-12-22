//! QA-012, default build: `explain` is not compiled in, and the binary says how to turn it on.
#![cfg(not(feature = "explain"))]

use std::process::{Command, Stdio};

#[test]
fn explain_is_a_usage_error_that_names_the_feature() {
    for args in [&["explain"][..], &["explain", "--dry-run"]] {
        let o = Command::new(env!("CARGO_BIN_EXE_pulse"))
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(64), "{args:?}");
        assert!(o.stdout.is_empty());
        assert!(String::from_utf8_lossy(&o.stderr).contains("--features explain"));
    }
}
