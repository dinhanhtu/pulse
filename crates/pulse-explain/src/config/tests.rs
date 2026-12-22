use super::*;

fn bad(text: &str) -> (String, String) {
    match parse(text) {
        Err(LoadError::Invalid { key, message }) => (key, message),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

const MINIMAL: &str = "[runtime]\nkind = \"llama-cli\"\nmodel = \"/opt/m/model.gguf\"\n";

#[test]
fn a_minimal_file_gets_the_documented_defaults() {
    let c = parse(MINIMAL).unwrap();
    assert_eq!(c.kind, RuntimeKind::LlamaCli);
    assert_eq!(c.command, "llama-cli");
    assert_eq!(c.model.as_deref(), Some("/opt/m/model.gguf"));
    assert_eq!(
        (c.threads, c.context, c.max_tokens, c.gpu_layers),
        (None, 2048, 400, 0)
    );
    assert_eq!((c.timeout_secs, c.memory_mib), (120, 4096));
    assert_eq!(c.hard_cap, HardCap::Off);
}

#[test]
fn the_kind_is_required_and_named_when_missing() {
    assert_eq!(
        bad("[runtime]\nmodel = \"/opt/m.gguf\"\n").0,
        "runtime.kind"
    );
    assert_eq!(bad("").0, "runtime.kind");
    assert_eq!(bad("[runtime]\nkind = \"vim\"\n").0, "runtime.kind");
}

#[test]
fn unknown_keys_are_rejected_with_the_key_named() {
    let (_, m) = bad("[runtime]\nkind = \"ollama\"\nspeed = 3\n");
    assert!(m.contains("speed"), "{m}");
    let (_, m) = bad("[runtime]\nkind = \"ollama\"\n[extra]\nx = 1\n");
    assert!(m.contains("extra"), "{m}");
}

#[test]
fn out_of_range_numbers_name_their_key() {
    for (line, key) in [
        ("[limits]\ntimeout_secs = 4", "limits.timeout_secs"),
        ("[limits]\ntimeout_secs = 601", "limits.timeout_secs"),
        ("[limits]\nmemory_mib = 255", "limits.memory_mib"),
        ("[runtime]\nthreads = 0", "runtime.threads"),
        ("[runtime]\ncontext = 100", "runtime.context"),
        ("[runtime]\nmax_tokens = 5000", "runtime.max_tokens"),
        ("[runtime]\ngpu_layers = 1000", "runtime.gpu_layers"),
    ] {
        let text = if line.starts_with("[runtime]") {
            format!("{line}\nkind = \"ollama\"\n")
        } else {
            format!("[runtime]\nkind = \"ollama\"\n{line}\n")
        };
        assert_eq!(bad(&text).0, key, "{line}");
    }
    assert!(
        parse("[runtime]\nkind = \"ollama\"\n[limits]\ntimeout_secs = 5\nmemory_mib = 256\n")
            .is_ok()
    );
    assert!(parse("[runtime]\nkind = \"ollama\"\n[limits]\ntimeout_secs = 600\n").is_ok());
}

#[test]
fn a_wrong_type_names_its_key() {
    let (k, _) = bad("[runtime]\nkind = \"ollama\"\n[limits]\ntimeout_secs = \"soon\"\n");
    assert_eq!(k, "limits.timeout_secs");
}

#[test]
fn the_model_must_be_absolute_for_files_but_not_for_ollama() {
    let (k, _) = bad("[runtime]\nkind = \"llama-cli\"\nmodel = \"model.gguf\"\n");
    assert_eq!(k, "runtime.model");
    let (k, _) = bad("[runtime]\nkind = \"custom\"\ncommand = \"/bin/x\"\nmodel = \"m.gguf\"\n");
    assert_eq!(k, "runtime.model");
    let c = parse("[runtime]\nkind = \"ollama\"\nmodel = \"qwen2.5-coder:3b\"\n").unwrap();
    assert_eq!(c.model.as_deref(), Some("qwen2.5-coder:3b"));
    assert_eq!(
        parse("[runtime]\nkind = \"llama-cli\"\n").unwrap().model,
        None
    );
}

#[test]
fn custom_needs_a_command_and_only_known_placeholders() {
    assert_eq!(bad("[runtime]\nkind = \"custom\"\n").0, "runtime.command");
    let (k, m) = bad(
        "[runtime]\nkind = \"custom\"\ncommand = \"/bin/x\"\nargs = [\"-p\", \"{prompt}\", \"{shell}\"]\n",
    );
    assert_eq!(k, "runtime.args");
    assert!(m.contains("{shell}"), "{m}");
    let ok = "[runtime]\nkind = \"custom\"\ncommand = \"/bin/x\"\nargs = [\"{model}\", \"{threads}\", \"{ctx}\", \"{max_tokens}\", \"{prompt}\"]\n";
    assert!(parse(ok).is_ok());
}

#[test]
fn the_hard_cap_accepts_off_and_auto_only() {
    let c = parse("[runtime]\nkind = \"ollama\"\nhard_cap = \"auto\"\n").unwrap();
    assert_eq!(c.hard_cap, HardCap::Auto);
    assert_eq!(
        bad("[runtime]\nkind = \"ollama\"\nhard_cap = \"yes\"\n").0,
        "runtime.hard_cap"
    );
}

#[test]
fn the_example_parses_validates_and_names_the_newer_binary() {
    let c = parse(EXAMPLE).unwrap();
    assert_eq!(c.kind, RuntimeKind::LlamaCli);
    assert!(EXAMPLE.contains("llama-completion"));
    assert!(!EXAMPLE.contains("/home"));
}

#[test]
fn the_default_path_follows_xdg_then_home() {
    assert_eq!(
        default_path(Some("/x/cfg"), Some("/h")),
        Some(PathBuf::from("/x/cfg/pulse/explain.toml"))
    );
    assert_eq!(
        default_path(None, Some("/h")),
        Some(PathBuf::from("/h/.config/pulse/explain.toml"))
    );
    assert_eq!(
        default_path(Some(""), Some("/h")),
        default_path(None, Some("/h"))
    );
    assert_eq!(default_path(Some("rel"), None), None);
    assert_eq!(default_path(None, None), None);
}

#[test]
fn a_missing_file_is_not_an_error_of_the_user() {
    let p = Path::new("/nonexistent-dir-for-test/explain.toml");
    assert!(matches!(load(p), Err(LoadError::Missing(q)) if q == p));
}
