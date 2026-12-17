use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("grid_clean_sync")
        .unwrap()
        .assert()
        .success();
}