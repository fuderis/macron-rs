use macron_inputln::inputln;
use std::io::Write;
use std::process::{Command, Stdio};

const CHILD_ENV: &str = "MACRON_INPUTLN_TEST_CHILD";

/// Runs the real `inputln!` macro in a child process with a piped stdin,
/// so the test never blocks on (or depends on) an interactive console.
#[test]
fn test_inputln() {
    if std::env::var_os(CHILD_ENV).is_some() {
        let input = inputln!("Enter word 'Test': ");
        assert_eq!(input, "Test");
        return;
    }

    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "test_inputln", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(b"Test\n").unwrap();

    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "child failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("Enter word 'Test': "));
}
