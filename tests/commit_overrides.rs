use std::{fs, path::Path, process::Command};

use tempfile::tempdir;

const CONFIG: &str = r#"[release]
branch = "main"
tag_prefix = "v"

[[version_files]]
path = "pyproject.toml"
key = "project.version"

[changelog.sections]
feat = "Added"
fix = "Fixed"
"#;

/// A repository at 1.2.0 whose only unreleased commit is marked breaking.
fn repository_with_breaking_commit(path: &Path) -> String {
    git(path, &["init", "-b", "main"]);
    git(path, &["config", "user.name", "Relx Test"]);
    git(path, &["config", "user.email", "relx@example.com"]);
    git(path, &["config", "commit.gpgSign", "false"]);
    git(path, &["config", "tag.gpgSign", "false"]);
    git(
        path,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/demo.git",
        ],
    );
    fs::write(
        path.join("pyproject.toml"),
        "[project]\nname = \"demo\"\nversion = \"1.2.0\"\n",
    )
    .expect("write pyproject");
    fs::write(path.join("relx.toml"), CONFIG).expect("write config");
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "chore: initial release"]);
    git(path, &["tag", "v1.2.0"]);

    fs::write(path.join("feature.txt"), "search\n").expect("write feature");
    git(path, &["add", "."]);
    git(
        path,
        &[
            "commit",
            "-m",
            "feat(search)!: replace the search backend (#7)",
        ],
    );
    git_output(path, &["rev-parse", "HEAD"])
}

#[test]
fn breaking_commit_bumps_major_without_an_override() {
    let dir = tempdir().expect("tempdir");
    repository_with_breaking_commit(dir.path());

    let output = relx(dir.path(), &["release", "pr", "--dry-run"]);
    assert!(output.contains("2.0.0"), "{output}");
    assert!(output.contains("Breaking Changes"), "{output}");
}

#[test]
fn override_reclassifies_a_merged_commit() {
    let dir = tempdir().expect("tempdir");
    let sha = repository_with_breaking_commit(dir.path());
    let config = format!(
        "{CONFIG}\n[[commit_overrides]]\ncommit = \"{}\"\nmessage = \"feat(search): replace the search backend (#7)\"\n",
        &sha[..10]
    );
    fs::write(dir.path().join("relx.toml"), config).expect("write config");
    git(
        dir.path(),
        &["commit", "-am", "chore: reclassify the search change"],
    );

    let output = relx(dir.path(), &["release", "pr", "--dry-run"]);
    assert!(output.contains("1.3.0"), "{output}");
    assert!(!output.contains("2.0.0"), "{output}");
    assert!(!output.contains("Breaking Changes"), "{output}");
    assert!(output.contains("replace the search backend"), "{output}");
}

#[test]
fn override_must_be_a_conventional_commit_with_a_real_sha() {
    let dir = tempdir().expect("tempdir");
    repository_with_breaking_commit(dir.path());
    for (commit, message, expected) in [
        ("abc", "feat: ok", "at least 7 hex characters"),
        (
            "abcdef0",
            "not conventional",
            "is not a conventional commit",
        ),
    ] {
        let config = format!(
            "{CONFIG}\n[[commit_overrides]]\ncommit = \"{commit}\"\nmessage = \"{message}\"\n"
        );
        fs::write(dir.path().join("relx.toml"), config).expect("write config");
        let output = Command::new(env!("CARGO_BIN_EXE_relx"))
            .args(["release", "pr", "--dry-run"])
            .current_dir(dir.path())
            .output()
            .expect("run relx");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(expected), "{stderr}");
    }
}

fn relx(path: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_relx"))
        .args(args)
        .current_dir(path)
        .output()
        .expect("run relx");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{text}");
    text
}

fn git(path: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(path)
        .status()
        .expect("git should run");
    assert!(status.success(), "git {args:?} failed");
}

fn git_output(path: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(path)
        .output()
        .expect("git should run");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}
