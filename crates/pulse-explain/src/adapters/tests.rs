use super::*;
use crate::config::parse;

fn cfg(text: &str) -> ExplainConfig {
    parse(text).unwrap()
}

#[test]
fn llama_cli_gets_the_verified_flag_set_with_the_prompt_as_one_element() {
    let c = cfg("[runtime]\nkind = \"llama-cli\"\nmodel = \"/m/a.gguf\"\nthreads = 3\n");
    let spec = build(&c, "why; rm -rf ~ $(id)\nline two", 8);
    assert_eq!(spec.program, PathBuf::from("llama-cli"));
    assert_eq!(
        spec.argv,
        [
            "-m",
            "/m/a.gguf",
            "-p",
            "why; rm -rf ~ $(id)\nline two",
            "-t",
            "3",
            "-c",
            "2048",
            "-n",
            "400",
            "-ngl",
            "0",
            "--no-display-prompt",
            "--no-conversation",
            "--offline",
            "--log-disable"
        ]
    );
}

#[test]
fn threads_default_to_half_the_cpus_and_at_least_one() {
    let c = cfg("[runtime]\nkind = \"llama-cli\"\nmodel = \"/m/a.gguf\"\n");
    let t = |cpus| build(&c, "p", cpus).argv[5].clone();
    assert_eq!(
        (t(8), t(1), t(2), t(0)),
        ("4".into(), "1".into(), "1".into(), "1".into())
    );
}

#[test]
fn ollama_is_run_with_the_model_name_and_no_keepalive() {
    let c =
        cfg("[runtime]\nkind = \"ollama\"\nmodel = \"tiny:3b\"\ncommand = \"/usr/bin/ollama\"\n");
    let spec = build(&c, "the prompt", 4);
    assert_eq!(spec.program, PathBuf::from("/usr/bin/ollama"));
    assert_eq!(
        spec.argv,
        [
            "run",
            "tiny:3b",
            "the prompt",
            "--keepalive",
            "0",
            "--nowordwrap"
        ]
    );
}

#[test]
fn custom_substitutes_every_placeholder_once_and_keeps_the_rest() {
    let c = cfg(
        "[runtime]\nkind = \"custom\"\ncommand = \"/bin/x\"\nmodel = \"/m/{prompt}.gguf\"\nthreads = 2\n\
         args = [\"--m={model}\", \"{threads}/{ctx}/{max_tokens}\", \"{prompt}\", \"plain\", \"{{x\"]\n",
    );
    let spec = build(&c, "hi {model} there", 8);
    assert_eq!(
        spec.argv,
        [
            "--m=/m/{prompt}.gguf",
            "2/2048/400",
            "hi {model} there",
            "plain",
            "{{x"
        ]
    );
}
