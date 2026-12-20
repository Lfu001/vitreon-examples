# Vitreon examples

Build an Iced desktop task list and explore four focused Rust programs with [Vitreon at 0547e1d](https://github.com/Lfu001/vitreon/tree/0547e1d175617075fc04c277c9f3244d42efcc06).

## Set up

Use macOS or Linux with Git, Rustup and a working Rust linker. You need SSH read access to the private Vitreon repository. From this checkout, run `cargo fetch --locked`. Rustup uses the [pinned toolchain](rust-toolchain.toml) and Cargo uses the Git CLI. No sibling checkout is required.

## Run the desktop task list

Use a desktop session on macOS or Linux (X11 or Wayland). The app uses the Iced software renderer.

```sh
cargo run --locked --bin tasks
```

1. In **My tasks**, type a task and press Enter or click **Add task**.
2. Click **Edit**, change the title and click **Save**. Check the box to finish the task. Use **Open** and **Done** to see how the list changes.
3. Close and reopen the app with the same command. Your task should still appear under **Done**. Click **Delete** and then **Confirm delete** to remove it.

Each launch uses one list. Use a supported local filesystem for persistent data.

| Arguments after `--bin tasks` | Where your tasks live |
| --- | --- |
| None | The current user's global `vitreon-tasks` database, shared across projects |
| `-- --project` | This checkout's own list. Run from the directory containing [vitreon.toml](vitreon.toml). Keep the generated `.vitreon/` locator local. |
| `-- --temporary` | A fresh in-memory list discarded on exit |

Follow [the Iced update loop](src/bin/tasks/main.rs) from a button press to a background save. [The store](src/bin/tasks/store.rs) opens the selected target, creates it only when missing, submits a typed write and checks the committed row count. The storage mode travels from `Target<M>` to `Database<List, ReadWrite, M>`. The write helper requires `OperationFor<List, P, I>` so Rust can check each operation against the schema and its parameters. The app reloads the list in descending ID order for the UI. This small-list example keeps all rows in memory and serializes writes. If a save reports an error, reopen the same persistent list and check the result before trying again.

## Explore specific operations

These four command-line programs each start with fresh data.

### Insert a row and read it back

[Minimal](src/bin/minimal.rs) uses `commands!` to name an insert and a lookup inside `Database::transaction`. The lookup sees the new quantity. After commit, `committed.value` holds that quantity and `committed.outputs.into_named().insert` holds the inserted row count.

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

[The desktop tests](src/bin/tasks/tests.rs) exercise the Iced interface without a display and reopen both managed lists in a second process with isolated user directories. [The integration tests](tests/output.rs) run the four command-line programs and check their exit status and standard output. To inspect the dependency's API locally, run `cargo doc --locked -p vitreon --no-deps --open`.

[CI](.github/workflows/ci.yml) needs a repository secret named `VITREON_READ_TOKEN` with read-only access to the contents of `Lfu001/vitreon`. Only the private checkout step receives it. The dependency must be available for the checks to pass. When updating the library revision, change the commit in Cargo.toml, CI and this guide, regenerate Cargo.lock and run the checks in a fresh checkout.
