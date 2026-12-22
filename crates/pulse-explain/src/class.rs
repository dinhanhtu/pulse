//! Reduces a cgroup path to a class by its shape (CT-007): which top-level slice it sits in and
//! what kind of leaf it is. The unit's name is never carried on.

use pulse_core::procs::UnitPath;

use crate::input::WhoClass;

/// Leaf prefixes that systemd and the container runtimes use for a container's scope.
const CONTAINER_LEAVES: [&str; 4] = ["docker-", "libpod-", "crio-", "containerd-"];

pub fn who(path: &UnitPath) -> WhoClass {
    let mut parts = path.0.iter().map(String::as_str).filter(|c| !c.is_empty());
    let Some(top) = parts.next() else {
        return WhoClass::Unknown;
    };
    let rest: Vec<&str> = parts.collect();
    let leaf_is = |p: &str| rest.iter().any(|c| c.starts_with(p));
    match top {
        "machine.slice" => WhoClass::Container,
        "system.slice" if CONTAINER_LEAVES.iter().any(|p| leaf_is(p)) => WhoClass::Container,
        "system.slice" | "init.scope" => WhoClass::SystemService,
        "user.slice"
            if rest
                .iter()
                .any(|c| *c == "app.slice" || c.starts_with("app-")) =>
        {
            WhoClass::Application
        }
        "user.slice" => WhoClass::UserSession,
        _ => WhoClass::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(p: &str) -> WhoClass {
        who(&UnitPath::parse(p))
    }

    #[test]
    fn each_shape_maps_to_its_class() {
        assert_eq!(of("/system.slice/svc-a.service"), WhoClass::SystemService);
        assert_eq!(of("/init.scope"), WhoClass::SystemService);
        assert_eq!(
            of("/user.slice/user-1.slice/session-3.scope"),
            WhoClass::UserSession
        );
        assert_eq!(
            of("/user.slice/user-1.slice/user@1.service/app.slice/app-sample.scope"),
            WhoClass::Application
        );
        assert_eq!(of("/system.slice/docker-abc.scope"), WhoClass::Container);
        assert_eq!(of("/machine.slice/machine-a.scope"), WhoClass::Container);
    }

    #[test]
    fn anything_else_is_unknown() {
        assert_eq!(of("/"), WhoClass::Unknown);
        assert_eq!(of(""), WhoClass::Unknown);
        assert_eq!(of("/weird/place"), WhoClass::Unknown);
        assert_eq!(of("//"), WhoClass::Unknown);
    }
}
