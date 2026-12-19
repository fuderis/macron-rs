use macron_input::input;
use std::process::{Command, Stdio};
use std::io::Write;

const CHILD_ENV: &str = "MACRON_INPUT_TEST_CHILD";

/// Runs the real `input!` macro in a child process with a piped stdin,
/// so the test never blocks on (or depends on) an interactive console.
#[test]
fn test_input() {
    if std::env::var_os(CHILD_ENV).is_some() {
        let mut lines = input!("Enter in order '0', '1', '2': ");

        for i in 0..=2 {
            let text = lines.next().expect("stdin ended early").unwrap();
            assert_eq!(text, format!("{i}"));
        }

        assert!(lines.next().is_none());
        return;
    }

    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "test_input", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(b"0\n1\n2\n").unwrap();

    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "child failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("Enter in order '0', '1', '2': "));
}
