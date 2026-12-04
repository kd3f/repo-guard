//! Integration tests for staged-index validation.

mod common;

use std::process::Command;

use common::git_fixture::TestGitRepo;

#[test]
fn check_blocks_large_staged_blob() {
    let repo = TestGitRepo::new();
    let root = repo.root();

    init_repo(&repo);

    let large = vec![0u8; 60 * 1024 * 1024];
    repo.write_file("big.bin", &large);
    repo.git_add("big.bin");

    let output = Command::new(env!("CARGO_BIN_EXE_repo-guard"))
        .args(["check"])
        .current_dir(root)
        .output()
        .expect("check");

    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("blob.lfs_required") || text.contains("big.bin"));
    assert!(text.contains("git lfs track"));
}

#[test]
fn check_accepts_small_staged_file() {
    let repo = TestGitRepo::new();
    let root = repo.root();
    init_repo(&repo);

    repo.write_file("small.txt", b"hello");
    repo.git_add("small.txt");

    let output = Command::new(env!("CARGO_BIN_EXE_repo-guard"))
        .args(["check"])
        .current_dir(root)
        .output()
        .expect("check");

    assert!(output.status.success());
}

#[test]
fn check_accepts_staged_deletion() {
    let repo = TestGitRepo::new();
    let root = repo.root();
    init_repo(&repo);

    repo.write_file("remove-me.txt", b"bye");
    repo.git_add("remove-me.txt");
    repo.git_commit_no_verify("add file");

    std::fs::remove_file(root.join("remove-me.txt")).expect("remove file");
    repo.git_add("remove-me.txt");

    let output = Command::new(env!("CARGO_BIN_EXE_repo-guard"))
        .args(["check"])
        .current_dir(root)
        .output()
        .expect("check");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn check_accepts_staged_rename() {
    let repo = TestGitRepo::new();
    let root = repo.root();
    init_repo(&repo);

    repo.write_file("old-name.txt", b"content");
    repo.git_add("old-name.txt");
    repo.git_commit_no_verify("add file");

    repo.run_git(&["mv", "old-name.txt", "new-name.txt"]);

    let output = Command::new(env!("CARGO_BIN_EXE_repo-guard"))
        .args(["check"])
        .current_dir(root)
        .output()
        .expect("check");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn init_repo(repo: &TestGitRepo) {
    Command::new(env!("CARGO_BIN_EXE_repo-guard"))
        .args(["init", "--apply"])
        .current_dir(repo.root())
        .output()
        .expect("init");
}
