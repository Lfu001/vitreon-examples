# Vitreon examples

Run four small Rust programs against [Vitreon at 32b33ea](https://github.com/Lfu001/vitreon/tree/32b33eac6c440839e612922ef4ffce983752422d). Each run starts with fresh data.

## Set up

Use macOS or Linux with Git, Rustup and a working Rust linker. You need SSH read access to the private Vitreon repository. From this checkout, run `cargo fetch --locked`. Rustup uses the [pinned toolchain](rust-toolchain.toml) and Cargo uses the Git CLI. No sibling checkout is required.

## Run the programs

### Insert a row and read it back

[Minimal](src/bin/minimal.rs) records a write followed by a lookup in a single command buffer. The read sees the new quantity. The write count becomes available after commit.

```sh
cargo run --locked --bin minimal
```

```text
Inserted 1 row. SKU 42 has 3 units.
```

### Reserve inventory

[Inventory](src/bin/inventory.rs) starts with three units. Each transaction checks availability and deducts two units in one conditional update. The second request matches no rows because only one unit remains.

```sh
cargo run --locked --bin inventory
```

```text
Requested 2 units. Rows updated: 1.
Requested 2 units. Rows updated: 0.
SKU 42 remaining: 1
```

### Verify a backup

Use a temporary directory on a local filesystem for this program and the migration below. Both create disposable directories and remove them on normal exit.

[Backup](src/bin/backup.rs) checks the source commit, saves an archive, restores into a new directory and reads every restored ID in order. The 1 MiB limits cover this fixture. Size archive and restore limits separately for real data.

```sh
cargo run --locked --bin backup
```

```text
Verified the source commit and all 3 restored rows.
```

### Rename a column

[Migration](src/bin/migration.rs) appends a step to the schema history, renames `available` to `on_hand` and reopens the migrated database to verify the original quantity.

```sh
cargo run --locked --bin migration
```

```text
Migrated SKU 42. Units on hand: 3.
```

## Develop and test

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[The integration tests](tests/output.rs) run all four programs and check their exit status and standard output. To inspect the dependency's API locally, run `cargo doc --locked -p vitreon --no-deps --open`.

[CI](.github/workflows/ci.yml) needs a repository secret named `VITREON_READ_TOKEN` with read-only access to the contents of `Lfu001/vitreon`. Only the private checkout step receives it. The dependency must be available for the checks to pass. When updating the library revision, change the commit in Cargo.toml, CI and this guide, regenerate Cargo.lock and run the checks in a fresh checkout.
