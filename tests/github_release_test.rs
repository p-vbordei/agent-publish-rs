//! Mirrors tests/registries/github-release.test.ts.

use std::cell::RefCell;
use std::collections::HashMap;

use agent_publish::registries::npm::{Env, SpawnFn, SpawnResult};
use agent_publish::{github_release, GithubReleaseOpts};

type Calls = std::rc::Rc<RefCell<Vec<Vec<String>>>>;
type NextResult = std::rc::Rc<RefCell<Option<SpawnResult>>>;

fn capture() -> (SpawnFn, Calls, NextResult) {
    let calls: std::rc::Rc<RefCell<Vec<Vec<String>>>> = std::rc::Rc::new(RefCell::new(vec![]));
    let next: std::rc::Rc<RefCell<Option<SpawnResult>>> = std::rc::Rc::new(RefCell::new(None));
    let calls_c = calls.clone();
    let next_c = next.clone();
    let f: SpawnFn = Box::new(move |_cmd, args, _env| {
        calls_c.borrow_mut().push(args.to_vec());
        next_c.borrow_mut().take().unwrap_or(SpawnResult {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        })
    });
    (f, calls, next)
}

#[test]
fn dry_run_skips_gh_returns_predicted_url() {
    let (spawn, calls, _) = capture();
    let env: Env = HashMap::new();
    let r = github_release(GithubReleaseOpts {
        repo: "p-vbordei/agent-id",
        version: "0.2.0",
        notes: "### Added\n- thing\n",
        draft: false,
        prerelease: false,
        dry_run: true,
        spawn: &spawn,
        env: &env,
        cwd: "/tmp/x",
    })
    .unwrap();
    assert!(calls.borrow().is_empty());
    assert_eq!(
        r.url.as_deref(),
        Some("https://github.com/p-vbordei/agent-id/releases/tag/v0.2.0")
    );
}

#[test]
fn real_release_invokes_gh_with_notes_file() {
    let (spawn, calls, next) = capture();
    *next.borrow_mut() = Some(SpawnResult {
        stdout: "https://github.com/p-vbordei/agent-id/releases/tag/v0.2.0\n".into(),
        stderr: String::new(),
        code: 0,
    });
    let env: Env = HashMap::new();
    let r = github_release(GithubReleaseOpts {
        repo: "p-vbordei/agent-id",
        version: "0.2.0",
        notes: "### Added\n- thing\n",
        draft: false,
        prerelease: false,
        dry_run: false,
        spawn: &spawn,
        env: &env,
        cwd: "/tmp/x",
    })
    .unwrap();
    let args = &calls.borrow()[0];
    assert!(args.iter().any(|a| a == "release"));
    assert!(args.iter().any(|a| a == "create"));
    assert!(args.iter().any(|a| a == "v0.2.0"));
    assert!(args.iter().any(|a| a == "--notes-file"));
    assert_eq!(
        r.url.as_deref(),
        Some("https://github.com/p-vbordei/agent-id/releases/tag/v0.2.0")
    );
}

#[test]
fn passes_draft_and_prerelease_flags() {
    let (spawn, calls, next) = capture();
    *next.borrow_mut() = Some(SpawnResult {
        stdout: "https://github.com/o/r/releases/tag/v1".into(),
        stderr: String::new(),
        code: 0,
    });
    let env: Env = HashMap::new();
    github_release(GithubReleaseOpts {
        repo: "o/r",
        version: "1.0.0",
        notes: "x",
        draft: true,
        prerelease: true,
        dry_run: false,
        spawn: &spawn,
        env: &env,
        cwd: "/tmp/x",
    })
    .unwrap();
    let args = &calls.borrow()[0];
    assert!(args.iter().any(|a| a == "--draft"));
    assert!(args.iter().any(|a| a == "--prerelease"));
}

#[test]
fn failure_returns_registry_error() {
    let (spawn, _calls, next) = capture();
    *next.borrow_mut() = Some(SpawnResult {
        stdout: String::new(),
        stderr: "release exists".into(),
        code: 1,
    });
    let env: Env = HashMap::new();
    let err = github_release(GithubReleaseOpts {
        repo: "o/r",
        version: "1.0.0",
        notes: "x",
        draft: false,
        prerelease: false,
        dry_run: false,
        spawn: &spawn,
        env: &env,
        cwd: "/tmp/x",
    })
    .unwrap_err();
    assert!(format!("{err}").contains("release exists"));
}
