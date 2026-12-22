# Task list

Add, edit and filter tasks in a desktop app. Iced handles the interface and Vitreon stores tasks locally.

![A task list with two completed items and three open items](assets/screenshot.png)

## Run the app

Use Rustup, Git and a Rust linker on macOS or Linux with a desktop session. Linux requires X11 or Wayland. From this directory, run

```sh
cargo run --locked
```

Type a task and press Enter. Check it off, close the app and run the same command again. The task should appear under **Done**.

## Choose where tasks live

| Command | Storage |
| --- | --- |
| `cargo run --locked` | One list for your OS user, shared across projects |
| `cargo run --locked -- --project` | A list for this checkout, identified using [vitreon.toml](vitreon.toml) |
| `cargo run --locked -- --temporary` | A fresh list that disappears when you close the app |

## Follow a change

1. [The Iced update loop](src/main.rs) turns a button press into a change and runs the save in the background.
2. [The store](src/store.rs) opens or creates the database for the selected target. It commits a typed write, checks the row count and reloads the list.
3. The app displays the newest tasks first. If a save fails, reopen the persistent list and check its contents before retrying.

Run `cargo test --locked` to exercise the interface and verify that both persistent lists survive a restart. [The tests](src/tests.rs) use isolated directories and run without a display.
