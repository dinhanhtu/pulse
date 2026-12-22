use super::*;

fn env_of<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |k| {
        pairs
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.to_string())
    }
}

#[test]
fn an_empty_environment_asks_for_every_driver_cache_to_be_off() {
    let missing = missing(env_of(&[]));
    let names: Vec<_> = missing.iter().map(|(k, _)| *k).collect();
    assert!(names.contains(&"MESA_SHADER_CACHE_DISABLE"), "{names:?}");
    assert!(names.contains(&"__GL_SHADER_DISK_CACHE"), "{names:?}");
}

#[test]
fn nothing_is_missing_once_every_variable_is_set() {
    let all: Vec<_> = OFF.to_vec();
    assert!(missing(env_of(&all)).is_empty());
}

#[test]
fn a_user_value_that_keeps_the_cache_on_is_replaced() {
    let mut pairs: Vec<_> = OFF.to_vec();
    pairs.retain(|(k, _)| *k != "MESA_SHADER_CACHE_DISABLE");
    pairs.push(("MESA_SHADER_CACHE_DISABLE", "false"));
    let m = missing(env_of(&pairs));
    assert_eq!(m, vec![("MESA_SHADER_CACHE_DISABLE", "true")]);
}
