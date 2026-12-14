use assert_cmd::Command;

#[test]
fn strips_comments_from_stdin() {
    Command::cargo_bin("cli-comment-remover")
        .unwrap()
        .args(["-s", "c"])
        .write_stdin("int a = 1; // drop\n")
        .assert()
        .success()
        .stdout("int a = 1; \n");
}
