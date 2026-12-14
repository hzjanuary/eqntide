//! Embeds build-tag metadata for shared release version resolution.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    emit_build_tag_env();
}

fn emit_build_tag_env() {
    println!("cargo:rerun-if-env-changed=EQNTIDE_BUILD_TAG");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");
    watch_git_refs();

    let raw_tag = non_empty_env("EQNTIDE_BUILD_TAG")
        .or_else(|| non_empty_env("GITHUB_REF_NAME"))
        .or_else(|| git_output(&["describe", "--tags", "--exact-match", "HEAD"]))
        .unwrap_or_default();
    // Cargo build directives occupy one line. Ignore malformed tag candidates.
    let build_tag = if raw_tag.contains(['\r', '\n', '\0']) {
        ""
    } else {
        &raw_tag
    };
    println!("cargo:rustc-env=EQNTIDE_BUILD_TAG_RAW={build_tag}");
}

fn watch_git_refs() {
    let head_ref = git_output(&["symbolic-ref", "--quiet", "HEAD"]);
    let mut args = vec![
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "HEAD",
        "--git-path",
        "packed-refs",
        "--git-path",
        "refs/tags",
    ];
    if let Some(head_ref) = head_ref.as_deref() {
        args.extend(["--git-path", head_ref]);
    }

    if let Some(paths) = git_output(&args) {
        for path in paths.lines().filter(|path| Path::new(path).exists()) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn git_output(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()
        .map(|value| value.trim_end().to_owned())
        .filter(|value| !value.is_empty())
}
