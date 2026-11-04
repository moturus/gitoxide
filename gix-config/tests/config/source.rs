use std::path::Path;

use gix_config::Source;

#[test]
fn git_config_no_system() {
    assert_eq!(
        Source::GitInstallation.storage_location(&mut |name| {
            assert_eq!(
                name, "GIT_CONFIG_NOSYSTEM",
                "it only checks this var, and if set, nothing else"
            );
            Some("1".into())
        }),
        None
    );
    assert!(
        Source::GitInstallation
            .storage_location(&mut |name| {
                assert_eq!(
                    name, "GIT_CONFIG_NOSYSTEM",
                    "it only checks this var, and if set, nothing else"
                );
                Some("false".into())
            })
            .is_some(),
        "it treats the variable as boolean"
    );
    assert_eq!(
        Source::System.storage_location(&mut |name| {
            assert_eq!(
                name, "GIT_CONFIG_NOSYSTEM",
                "it only checks this var, and if set, nothing else"
            );
            Some("1".into())
        }),
        None
    );
    assert!(
        Source::System
            .storage_location(&mut |name| {
                match name {
                    "GIT_CONFIG_NOSYSTEM" => Some("false".into()),
                    "GIT_CONFIG_SYSTEM" => None,
                    _ => unreachable!("known set"),
                }
            })
            .is_some()
    );
}

#[test]
fn git_config_system() {
    assert_eq!(
        Source::System
            .storage_location(&mut |name| {
                match name {
                    "GIT_CONFIG_NOSYSTEM" => None,
                    "GIT_CONFIG_SYSTEM" => Some("alternative".into()),
                    unexpected => unreachable!("unexpected env var: {unexpected}"),
                }
            })
            .expect("set"),
        Path::new("alternative"),
        "we respect the system config variable for overrides"
    );
}

#[test]
fn git_config_global() {
    for source in [Source::Git, Source::User] {
        assert_eq!(
            source
                .storage_location(&mut |name| {
                    assert_eq!(
                        name, "GIT_CONFIG_GLOBAL",
                        "it only checks this var, and if set, nothing else"
                    );
                    Some("alternative".into())
                })
                .expect("set"),
            Path::new("alternative"),
            "we respect the global config variable for 'git' overrides"
        );
    }
}

#[test]
fn git_config_user() {
    let location = Source::User.storage_location(&mut |name| match name {
        "GIT_CONFIG_GLOBAL" => None,
        "HOME" => Some("test-home".into()),
        unexpected => unreachable!("unexpected env var: {unexpected}"),
    });
    let expected = if cfg!(target_os = "motor") {
        Path::new("/user/cfg/gix.config")
    } else {
        Path::new("test-home/.gitconfig")
    };
    assert_eq!(location.as_deref(), Some(expected));
}

#[test]
#[cfg(target_os = "motor")]
fn git_config_user_without_home() {
    let location = Source::User.storage_location(&mut |name| {
        assert_eq!(name, "GIT_CONFIG_GLOBAL", "the native location does not depend on HOME");
        None
    });
    assert_eq!(location.as_deref(), Some(Path::new("/user/cfg/gix.config")));
}
