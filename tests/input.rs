use lp_simplex::simplex::{SimplexSolver, parse_lp};
use std::process::Command;

#[test]
fn parse_basic_lp() {
    let lp = parse_lp("2\r\n2\r\n1/2 1\r\n1 0 4\r\n0 1 3\r\n\r\n").unwrap();
    assert_eq!((lp.n, lp.m), (2, 2));
    assert_eq!(lp.c[0], "1/2".parse().unwrap());
    assert_eq!(lp.a.index(1, 0), &"0".parse().unwrap());
    assert_eq!(lp.b[1], "3".parse().unwrap());
}

#[test]
fn malformed_input_returns_errors() {
    for text in [
        "",
        "n\n1\n1",
        "1\nm\n1",
        "1\n1",
        "2\n1\n1\n1 2 3",
        "1\n1\n1/0\n1 2",
        "1\n1\n1",
        "1\n1\n1\n1",
        "1\n1\n1\n1 2 3",
        "1\n1\n1\nq 3",
        "1\n1\n1\n1 q",
        "1\n0\n1\n1 2",
    ] {
        assert!(parse_lp(text).is_err(), "{text:?}");
    }
    assert!(parse_lp(&format!("1\n{}\n1", usize::MAX)).is_err());
}

#[test]
fn inconsistent_program_dimensions_return_an_error() {
    let mut lp = parse_lp(include_str!("../examples/42.lp")).unwrap();
    lp.b.clear();
    assert!(SimplexSolver::new(lp).solve().is_err());
}

#[test]
fn default_cli_output_is_just_the_solution() {
    let output = Command::new(env!("CARGO_BIN_EXE_lp-simplex"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"Optimal solution\nObjective: 42\nPrimal: [4, 6]\nDual: [3, 5/2]\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn cli_reads_the_requested_file_and_reports_missing_files() {
    let command = |file| {
        Command::new(env!("CARGO_BIN_EXE_lp-simplex"))
            .arg(file)
            .output()
            .unwrap()
    };
    let output = command("examples/blowup.lp");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Objective: 1988/988027"));

    let output = command("missing.lp");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.lp"));
}
