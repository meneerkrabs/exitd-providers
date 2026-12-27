use std::process::{Command, Output};
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_exitd-providers"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn batch() {
    let result = cli(&["fixtures/lilac.provider", "fixtures/amber.provider"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, b"ok lilac\nok amber-1\n");
}
#[test]
fn diagnostics() {
    let r = cli(&[
        "fixtures/invalid.provider",
        "fixtures/lilac.provider",
        "fixtures/lilac.provider",
        "missing.provider",
    ]);
    assert_eq!(r.status.code(), Some(1));
    let errors = String::from_utf8(r.stderr).unwrap();
    for msg in [
        "line 2: InvalidId",
        "duplicate id lilac",
        "missing.provider",
    ] {
        assert!(errors.contains(msg));
    }
}
#[test]
fn usage() {
    assert_eq!(cli(&[]).status.code(), Some(2));
}
