const CI_WORKFLOW: &str = include_str!("../.github/workflows/ci.yml");
const RELEASE_WORKFLOW: &str = include_str!("../.github/workflows/release.yml");

#[test]
fn ci_checks_all_supported_operating_systems_with_the_lockfile() {
    for runner in ["ubuntu-24.04", "windows-2025"] {
        assert!(CI_WORKFLOW.contains(runner), "missing CI runner {runner}");
    }

    for command in [
        "cargo check --locked --all-targets",
        "cargo test --locked --all-targets",
        "cargo package --locked",
    ] {
        assert!(
            CI_WORKFLOW.contains(command),
            "missing CI command: {command}"
        );
    }
}

#[test]
fn release_builds_locked_binaries_for_native_linux_and_windows_targets() {
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        assert!(
            RELEASE_WORKFLOW.contains(target),
            "missing release target {target}"
        );
    }

    assert!(RELEASE_WORKFLOW.contains("cargo test --locked --all-targets"));
    assert!(RELEASE_WORKFLOW.contains(
        "cargo build --release --locked --target ${{ matrix.target }} --bin potoo-pseint"
    ));
    assert!(RELEASE_WORKFLOW.contains("Verify tag matches package version"));
}

#[test]
fn release_tests_extracted_executables_before_upload() {
    let upload = RELEASE_WORKFLOW
        .find("uses: actions/upload-artifact@v4")
        .unwrap();
    for (name, extraction) in [
        ("Test packaged Unix executable", "tar -xzf"),
        ("Test packaged Windows executable", "Expand-Archive"),
    ] {
        let start = RELEASE_WORKFLOW.find(name).unwrap();
        assert!(start < upload);
        let step = RELEASE_WORKFLOW[start..]
            .split_once("\n      - ")
            .unwrap()
            .0;
        for command in [
            extraction,
            "POTOO_PSEINT_TEST_BINARY",
            "cargo test --locked --test cli",
        ] {
            assert!(step.contains(command), "{name} is missing {command}");
        }
    }
}

#[test]
fn workflows_do_not_build_for_macos() {
    for workflow in [CI_WORKFLOW, RELEASE_WORKFLOW] {
        for target in ["macos", "apple-darwin"] {
            assert!(!workflow.contains(target), "unsupported target {target}");
        }
    }
}
