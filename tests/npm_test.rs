//! Mirrors tests/registries/npm.test.ts.

use std::cell::RefCell;
use std::collections::HashMap;

use agent_publish::registries::npm::{Env, SpawnFn, SpawnResult};
use agent_publish::{npm_publish, NpmPublishOpts};

fn scripted(scripts: Vec<SpawnResult>) -> (SpawnFn, std::rc::Rc<RefCell<Vec<Vec<String>>>>) {
    let calls: std::rc::Rc<RefCell<Vec<Vec<String>>>> = std::rc::Rc::new(RefCell::new(vec![]));
    let calls_clone = calls.clone();
    let scripts = RefCell::new(scripts.into_iter().collect::<Vec<_>>());
    let f: SpawnFn = Box::new(move |_cmd: &str, args: &[String], _env: &Env| {
        calls_clone.borrow_mut().push(args.to_vec());
        let mut s = scripts.borrow_mut();
        if s.is_empty() {
            SpawnResult {
                stdout: String::new(),
                stderr: String::new(),
                code: 0,
            }
        } else {
            s.remove(0)
        }
    });
    (f, calls)
}

#[test]
fn dry_run_invokes_npm_publish_dry_run_and_no_url() {
    let (spawn, calls) = scripted(vec![SpawnResult {
        stdout: "+ agent-id@0.2.0".into(),
        stderr: String::new(),
        code: 0,
    }]);
    let env: Env = HashMap::new();
    let r = npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "agent-id",
        version: "0.2.0",
        provenance: true,
        trusted_publisher: true,
        dry_run: true,
        spawn: &spawn,
        env: &env,
    })
    .unwrap();
    let args = &calls.borrow()[0];
    assert!(args.iter().any(|a| a == "--dry-run"));
    assert!(args.iter().any(|a| a == "--provenance"));
    assert!(r.url.is_none());
    assert_eq!(r.package.as_deref(), Some("agent-id"));
}

#[test]
fn real_publish_queries_integrity_and_returns_full_result() {
    let (spawn, _calls) = scripted(vec![
        SpawnResult {
            stdout: "+ agent-id@0.2.0".into(),
            stderr: String::new(),
            code: 0,
        },
        SpawnResult {
            stdout: "\"sha512-abc123==\"".into(),
            stderr: String::new(),
            code: 0,
        },
    ]);
    let env: Env = HashMap::new();
    let r = npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "agent-id",
        version: "0.2.0",
        provenance: true,
        trusted_publisher: true,
        dry_run: false,
        spawn: &spawn,
        env: &env,
    })
    .unwrap();
    assert_eq!(r.name, "npm");
    assert_eq!(
        r.url.as_deref(),
        Some("https://www.npmjs.com/package/agent-id/v/0.2.0")
    );
    assert_eq!(r.sha256.as_deref(), Some("sha512-abc123=="));
    assert_eq!(r.provenance, Some(true));
}

#[test]
fn publish_failure_returns_registry_error() {
    let (spawn, _calls) = scripted(vec![SpawnResult {
        stdout: String::new(),
        stderr: "EPUBLISHCONFLICT".into(),
        code: 1,
    }]);
    let env: Env = HashMap::new();
    let err = npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "agent-id",
        version: "0.2.0",
        provenance: true,
        trusted_publisher: true,
        dry_run: false,
        spawn: &spawn,
        env: &env,
    })
    .unwrap_err();
    assert!(format!("{err}").contains("EPUBLISHCONFLICT"));
}

#[test]
fn trusted_publisher_false_requires_npm_token() {
    let (spawn, _calls) = scripted(vec![SpawnResult {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    }]);
    let env: Env = HashMap::new();
    let err = npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "agent-id",
        version: "0.2.0",
        provenance: true,
        trusted_publisher: false,
        dry_run: false,
        spawn: &spawn,
        env: &env,
    })
    .unwrap_err();
    assert!(format!("{err}").contains("NPM_TOKEN"));
}

#[test]
fn trusted_publisher_false_with_token_writes_userconfig() {
    let (spawn, calls) = scripted(vec![SpawnResult {
        stdout: "+ x@1.0.0".into(),
        stderr: String::new(),
        code: 0,
    }]);
    let mut env: Env = HashMap::new();
    env.insert("NPM_TOKEN".into(), "npm_FAKE".into());
    npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "x",
        version: "1.0.0",
        provenance: true,
        trusted_publisher: false,
        dry_run: true,
        spawn: &spawn,
        env: &env,
    })
    .unwrap();
    let args = &calls.borrow()[0];
    assert!(args.iter().any(|a| a == "--userconfig"));
}
