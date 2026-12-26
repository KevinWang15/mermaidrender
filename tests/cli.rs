use std::{
    io::Write,
    process::{Command, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_mermaidrender");

#[test]
fn file_and_pipe_inputs_match() {
    let mut pipe = Command::new(BIN)
        .args(["--scale", "1", "-o", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    pipe.stdin
        .take()
        .unwrap()
        .write_all(include_bytes!("../examples/sequence.mmd"))
        .unwrap();
    let output = pipe.wait_with_output().unwrap();
    assert!(output.status.success());
    let file = Command::new(BIN)
        .args(["-i", "examples/sequence.mmd", "--scale", "1"])
        .output()
        .unwrap();
    assert!(file.status.success());
    assert!(file.stderr.is_empty());
    assert!(file.stdout.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(output.stdout, file.stdout);
}

#[test]
fn invalid_source_keeps_stdout_clean() {
    let output = Command::new(BIN).arg("flowchart LR; A[").output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("line 1"));
}
