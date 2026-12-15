// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-apturl (AAA pattern).

use sigmaos_apturl::{AptPackageRequest, AptUrlBuilder, AptUrlError, AptUrlRequest, InstallAction};

#[test]
fn parses_https_scheme_and_channel() {
    // Arrange
    let url = "apt+https:foo,bar?channel=stable";

    // Act
    let req = AptUrlRequest::parse(url).unwrap();

    // Assert
    assert_eq!(req.channel.as_deref(), Some("stable"));
    assert_eq!(req.packages.len(), 2);
}

#[test]
fn scheme_matching_is_case_insensitive() {
    // Arrange & Act
    let req = AptUrlRequest::parse("APT:Slirp").unwrap();

    // Assert
    assert_eq!(req.packages[0].name, "slirp");
}

#[test]
fn package_names_are_normalized_to_lowercase() {
    // Arrange & Act
    let req = AptUrlRequest::parse("apt:Wireshark,tshark").unwrap();

    // Assert
    assert_eq!(req.packages[0].name, "wireshark");
    assert_eq!(req.packages[1].name, "tshark");
}

#[test]
fn pinned_version_flows_into_apt_command() {
    // Arrange
    let req = AptUrlRequest::parse("apt:firefox=115.0?confirm=1").unwrap();

    // Act
    let cmd = req.to_apt_command();

    // Assert
    assert_eq!(cmd, vec!["apt-get", "install", "-y", "firefox=115.0"]);
}

#[test]
fn reinstall_action_emits_reinstall_flag() {
    // Arrange
    let req = AptUrlRequest::parse("apt:bash?action=reinstall").unwrap();

    // Act
    let cmd = req.to_apt_command();

    // Assert
    assert_eq!(cmd, vec!["apt-get", "install", "--reinstall", "bash"]);
}

#[test]
fn unknown_action_parameter_is_rejected() {
    // Arrange & Act
    let err = AptUrlRequest::parse("apt:foo?action=downgrade").unwrap_err();

    // Assert
    assert_eq!(
        err,
        AptUrlError::InvalidParameter("unknown action 'downgrade'".into())
    );
}

#[test]
fn unrecognized_query_params_are_preserved_as_extras() {
    // Arrange & Act
    let req = AptUrlRequest::parse("apt:foo?foo=bar&baz").unwrap();

    // Assert
    assert_eq!(req.extra_params.get("foo").map(String::as_str), Some("bar"));
    assert_eq!(req.extra_params.get("baz").map(String::as_str), Some(""));
}

#[test]
fn confirm_variants_enable_auto_confirm() {
    // Arrange & Act
    for url in [
        "apt:a?confirm=auto",
        "apt:a?confirm=true",
        "apt:a?confirm=1",
    ] {
        let req = AptUrlRequest::parse(url).unwrap();
        assert!(req.auto_confirm, "{url} should auto-confirm");
    }
    let no = AptUrlRequest::parse("apt:a?confirm=no").unwrap();
    assert!(!no.auto_confirm);
}

#[test]
fn empty_and_comma_only_paths_have_no_packages() {
    // Arrange & Act & Assert
    assert_eq!(
        AptUrlRequest::parse("apt:,,,").unwrap_err(),
        AptUrlError::EmptyPackageList
    );
}

#[test]
fn package_request_rejects_leading_punctuation() {
    // Arrange & Act
    let err = AptPackageRequest::new(".hidden").unwrap_err();

    // Assert
    assert!(matches!(err, AptUrlError::InvalidPackageName(_)));
}

#[test]
fn builder_requires_at_least_one_package() {
    // Arrange & Act
    let err = AptUrlBuilder::new().build().unwrap_err();

    // Assert
    assert_eq!(err, AptUrlError::EmptyPackageList);
}

#[test]
fn builder_channel_and_action_flow_into_request() {
    // Arrange & Act
    let req = AptUrlBuilder::new()
        .add_package("htop")
        .unwrap()
        .action(InstallAction::Upgrade)
        .channel("backports")
        .build()
        .unwrap();

    // Assert
    assert_eq!(req.action, InstallAction::Upgrade);
    assert_eq!(req.channel.as_deref(), Some("backports"));
    assert_eq!(
        req.to_apt_command(),
        vec!["apt-get", "install", "--only-upgrade", "htop"]
    );
}

#[test]
fn malformed_url_without_scheme_is_rejected() {
    // Arrange & Act
    let err = AptUrlRequest::parse("just-a-package-name").unwrap_err();

    // Assert
    assert!(matches!(err, AptUrlError::MalformedUrl(_)));
}

#[test]
fn version_suffix_is_attached_without_mutating_name() {
    // Arrange & Act
    let pkg = AptPackageRequest::new("Vim").unwrap().with_version("9.0");

    // Assert
    assert_eq!(pkg.name, "vim");
    assert_eq!(pkg.target_version.as_deref(), Some("9.0"));
}
