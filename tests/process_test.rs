
use std::process::{Command, Stdio};

#[test]
fn test_child_process_count() {
    let binary_path = env!("CARGO_BIN_EXE_house_rapair_rust");

    let output = Command::new(binary_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("Failed to execute program");

    assert!(
        output.status.success(),
        "Program failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    let child_count = stdout
        .lines()
        .filter(|line| line.contains("passed barrier"))
        .count();

    assert_eq!(
        child_count,
        4,
        "Expected 4 child processes, found {}",
        child_count
    );
}
