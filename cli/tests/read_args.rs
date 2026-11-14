//! Argument rules of the read commands that need no chain.

use std::process::Command;

fn run(args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_lez-registry"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn search_needs_a_filter_and_show_a_valid_id() {
    let (c, e) = run(&["search"]);
    assert_eq!((c, e.contains("give --name, --author or --tag")), (1, true));
    let (c, e) = run(&["show", "not-an-id"]);
    assert_eq!((c, e.contains("not a 32-byte base58 id")), (1, true));
}
