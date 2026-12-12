use std::process::Command;

fn check(binary: &str, expected: &str) {
    let output = Command::new(binary).output().expect("start example");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

#[test]
fn minimal() {
    check(
        env!("CARGO_BIN_EXE_minimal"),
        "Inserted 1 row. SKU 42 has 3 units.\n",
    );
}

#[test]
fn inventory() {
    check(
        env!("CARGO_BIN_EXE_inventory"),
        "Requested 2 units. Rows updated: 1.\nRequested 2 units. Rows updated: 0.\nSKU 42 remaining: 1\n",
    );
}

#[test]
fn backup() {
    check(
        env!("CARGO_BIN_EXE_backup"),
        "Verified the source commit and all 3 restored rows.\n",
    );
}

#[test]
fn migration() {
    check(
        env!("CARGO_BIN_EXE_migration"),
        "Migrated SKU 42. Units on hand: 3.\n",
    );
}
