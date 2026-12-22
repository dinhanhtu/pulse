//! uid -> user name from `/etc/passwd`, read once. An unknown uid shows as its number.

use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Default)]
pub struct UserNames(HashMap<u32, String>);

impl UserNames {
    pub fn parse(passwd: &str) -> Self {
        let map = passwd
            .lines()
            .filter_map(|l| {
                let mut f = l.split(':');
                let name = f.next()?;
                let uid = f.nth(1)?.parse().ok()?;
                Some((uid, name.to_owned()))
            })
            .collect();
        Self(map)
    }

    pub fn load() -> Self {
        fs::read_to_string("/etc/passwd")
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }

    pub fn name(&self, uid: u32) -> String {
        self.0.get(&uid).cloned().unwrap_or_else(|| uid.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_and_unknown_uids() {
        let u = UserNames::parse(
            "root:x:0:0:r:/root:/bin/sh\nbad line\nuser:x:1000:100::/h:/bin/zsh\n",
        );
        assert_eq!(
            (u.name(0), u.name(1000), u.name(4242)),
            ("root".into(), "user".into(), "4242".into())
        );
    }
}
