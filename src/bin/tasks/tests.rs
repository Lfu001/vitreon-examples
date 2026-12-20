use super::*;
use futures::StreamExt;
use iced_test::{runtime, simulator};
use std::{env, fs, process::Command};

fn send(app: &mut App<vitreon::TemporaryStorage>, message: Message) {
    if let Some(mut stream) = runtime::task::into_stream(app.update(message)) {
        while let Some(action) = block_on(stream.next()) {
            if let runtime::Action::Output(result) = action {
                let _ = app.update(result);
            }
        }
    }
    assert_eq!(app.error, None);
    assert!(!app.saving);
}

fn click(app: &mut App<vitreon::TemporaryStorage>, label: &str) {
    let mut ui = simulator(app.view());
    ui.click(label).unwrap();
    let message = ui.into_messages().next().expect("button was enabled");
    send(app, message);
}

#[test]
fn manage_tasks() {
    let store = block_on(Store::open(&Target::temporary())).unwrap();
    let mut app = App::new(store, vec![], "Temporary");
    send(&mut app, Message::Draft("  ".into()));
    send(&mut app, Message::Add);
    assert!(app.entries.is_empty());

    let mut ui = simulator(app.view());
    ui.click(iced_test::selector::id("new")).unwrap();
    ui.typewrite("Plan a trip");
    for message in ui.into_messages() {
        send(&mut app, message);
    }
    click(&mut app, "Add task");
    assert!(simulator(app.view()).find("Plan a trip").is_ok());
    click(&mut app, "Edit");
    send(&mut app, Message::Rename("Book train tickets".into()));
    click(&mut app, "Save");
    send(&mut app, Message::Toggle(1, true));
    click(&mut app, "Open");
    assert!(simulator(app.view()).find("No open tasks.").is_ok());
    click(&mut app, "Done");
    assert!(simulator(app.view()).find("Book train tickets").is_ok());
    click(&mut app, "All");
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        Size::new(720., 630.),
        app.view(),
    );
    ui.snapshot(&theme()).unwrap();
    drop(ui);
    click(&mut app, "Delete");
    click(&mut app, "Cancel");
    assert_eq!(app.entries.len(), 1);
    click(&mut app, "Delete");
    click(&mut app, "Confirm delete");
    assert!(block_on(app.store.load()).unwrap().is_empty());
}

#[test]
fn restart() {
    // Isolate both managed locations from the user's real task lists.
    if let Ok(phase) = env::var("TASKS_TEST_PHASE") {
        for (target, name) in [
            (Target::global("test").unwrap(), "global"),
            (Target::project("test").unwrap(), "project"),
        ] {
            let store = block_on(Store::open(&target)).unwrap();
            let task = Entry {
                id: 1,
                title: name.to_owned(),
                done: true,
            };
            if phase == "create" {
                assert!(block_on(store.load()).unwrap().is_empty());
                block_on(store.apply(Change::Add(task))).unwrap();
            } else {
                assert_eq!(block_on(store.load()).unwrap(), [task]);
            }
        }
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::write(
        root.join("vitreon.toml"),
        include_str!("../../../vitreon.toml"),
    )
    .unwrap();
    for phase in ["create", "read"] {
        assert!(
            Command::new(env::current_exe().unwrap())
                .args(["--exact", "tests::restart"])
                .env("HOME", &root)
                .env("XDG_DATA_HOME", &root)
                .env("TASKS_TEST_PHASE", phase)
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
    }
}
