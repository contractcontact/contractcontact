use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_contractcontact"))
        .args(args)
        .output()
        .expect("failed to run contractcontact")
}

#[test]
fn no_arguments_returns_exit_code_2() {
    let output = run(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Usage:"));
}

#[test]
fn unknown_flag_returns_exit_code_2() {
    let output = run(&["--unknown-flag"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Usage:"));
}

#[test]
fn missing_file_returns_exit_code_2() {
    let path = "nonexistent-test-file.wasm";
    let output = run(&[path]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(path));
    assert!(!stderr.trim().is_empty());
}

#[test]
fn sample_returns_exit_code_0() {
    let output = run(&["--sample"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).unwrap();

    let expected = concat!(
        "found\n",
        "  contact  mailto:security@example.org\n",
        "  policy   https://example.org/security\n",
        "  expires  2027-12-31\n",
        "  This is what the author claims. It does not prove who they are.\n"
    );

    assert_eq!(stdout, expected);
}

#[test]
fn missing_contact_returns_exit_code_1() {
    let output = run(&["../testdata/missing.wasm"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).unwrap();

    assert_eq!(
        stdout,
        "missing\n  The author of this contract did not leave a contact.\n"
    );
}
