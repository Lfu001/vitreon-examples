mod store;

use futures::executor::block_on;
use iced::{
    Alignment::Center,
    Element, Fill, Font, Size, Task, Theme, border, color,
    theme::Palette,
    widget::{
        button, checkbox, column, container, operation, progress_bar, row, scrollable, space, text,
        text_input,
    },
    window,
};
use store::{Change, Entry, Store};
use vitreon::{StorageMode, Target};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    const NAME: &str = "vitreon-tasks";
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => run(Target::global(NAME)?, "Global"),
        [arg] if arg == "--project" => run(Target::project(NAME)?, "Project"),
        [arg] if arg == "--temporary" => run(Target::temporary(), "Temporary"),
        _ => Err("Usage: task-list [--project | --temporary]".into()),
    }
}

fn run<M: StorageMode>(
    target: Target<M>,
    location: &'static str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let store = block_on(Store::open(&target))?;
    let entries = block_on(store.load())?;
    iced::application(
        move || {
            (
                App::new(store.clone(), entries.clone(), location),
                operation::focus("new"),
            )
        },
        App::update,
        App::view,
    )
    .title("Vitreon Tasks")
    .theme(|_: &App<M>| theme())
    .window(window::Settings {
        size: Size::new(720., 630.),
        min_size: Some(Size::new(480., 410.)),
        ..Default::default()
    })
    .exit_on_close_request(false)
    .subscription(|_| window::close_requests().map(|_| Message::Close))
    .run()?;
    Ok(())
}

fn theme() -> Theme {
    Theme::custom(
        "Pine",
        Palette {
            background: color!(0xf4f6f4),
            text: color!(0x192f2a),
            primary: color!(0x116857),
            success: color!(0x168672),
            ..Palette::LIGHT
        },
    )
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Filter {
    All,
    Open,
    Done,
}

#[derive(Debug, Clone)]
enum Message {
    Draft(String),
    Add,
    Filter(Filter),
    Toggle(i64, bool),
    Edit(i64),
    Rename(String),
    Save,
    Confirm(i64),
    Delete(i64),
    Cancel,
    Close,
    Saved(Result<Vec<Entry>, String>),
}

enum Action {
    Edit(i64, String),
    Confirm(i64),
}

struct App<M: StorageMode> {
    store: Store<M>,
    entries: Vec<Entry>,
    location: &'static str,
    draft: String,
    filter: Filter,
    action: Option<Action>,
    saving: bool,
    closing: bool,
    error: Option<String>,
}

impl<M: StorageMode> App<M> {
    fn new(store: Store<M>, entries: Vec<Entry>, location: &'static str) -> Self {
        Self {
            store,
            entries,
            location,
            draft: String::new(),
            filter: Filter::All,
            action: None,
            saving: false,
            closing: false,
            error: None,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        if let Message::Close = message {
            if !self.saving {
                return iced::exit();
            }
            self.closing = true;
            return Task::none();
        }
        if let Message::Saved(result) = message {
            self.saving = false;
            match result {
                Ok(entries) => {
                    if entries.len() > self.entries.len() {
                        self.draft.clear();
                        if self.filter == Filter::Done {
                            self.filter = Filter::All;
                        }
                    }
                    if self.closing {
                        return iced::exit();
                    }
                    self.entries = entries;
                    self.action = None;
                }
                // A commit may have succeeded even when the refresh failed.
                // Avoid retrying a write until the user has reopened the list.
                Err(error) => self.error = Some(error),
            }
            return Task::none();
        }
        if self.saving || self.error.is_some() {
            return Task::none();
        }
        let change = match message {
            Message::Draft(value) => {
                self.draft = value;
                return Task::none();
            }
            Message::Add if !self.draft.trim().is_empty() => {
                // This app serializes writes and loads the newest ID first.
                let id = self.entries.first().map_or(1, |entry| entry.id + 1);
                Change::Add(Entry {
                    id,
                    title: self.draft.trim().into(),
                    done: false,
                })
            }
            Message::Filter(filter) => {
                self.filter = filter;
                self.action = None;
                return Task::none();
            }
            Message::Toggle(id, done) => Change::Toggle(id, done),
            Message::Edit(id) => {
                if let Some(entry) = self.entries.iter().find(|entry| entry.id == id) {
                    self.action = Some(Action::Edit(id, entry.title.clone()));
                    return operation::focus("edit").chain(operation::select_all("edit"));
                }
                return Task::none();
            }
            Message::Rename(value) => {
                if let Some(Action::Edit(_, title)) = &mut self.action {
                    *title = value;
                }
                return Task::none();
            }
            Message::Save => {
                let Some(Action::Edit(id, title)) = &self.action else {
                    return Task::none();
                };
                if title.trim().is_empty() {
                    return Task::none();
                }
                Change::Rename(*id, title.trim().into())
            }
            Message::Confirm(id) => {
                self.action = Some(Action::Confirm(id));
                return Task::none();
            }
            Message::Delete(id) => Change::Delete(id),
            Message::Cancel => {
                self.action = None;
                return Task::none();
            }
            _ => return Task::none(),
        };
        let store = self.store.clone();
        self.saving = true;
        Task::perform(
            async move { store.apply(change).await.map_err(|e| e.to_string()) },
            Message::Saved,
        )
    }

    fn view(&self) -> Element<'_, Message> {
        let total = self.entries.len();
        let done = self.entries.iter().filter(|task| task.done).count();
        let available = !self.saving && self.error.is_none();
        let add = (available && !self.draft.trim().is_empty()).then_some(Message::Add);
        let header = row![
            text("My tasks")
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .size(32),
            space().width(Fill),
            text(format!("{done} of {total} complete"))
                .size(15)
                .color(color!(0x50675f))
        ]
        .align_y(Center);
        let input = row![
            text_input("What needs doing?", &self.draft)
                .id("new")
                .padding(12)
                .on_input_maybe(available.then_some(Message::Draft))
                .on_submit_maybe(add.clone()),
            button("Add task").padding([12, 18]).on_press_maybe(add)
        ]
        .spacing(10);
        let tab = |label: &'static str, filter| {
            button(label)
                .padding([6, 14])
                .style(if self.filter == filter {
                    button::primary
                } else {
                    button::text
                })
                .on_press(Message::Filter(filter))
        };
        let filters = row![
            tab("All", Filter::All),
            tab("Open", Filter::Open),
            tab("Done", Filter::Done)
        ]
        .spacing(6);
        let mut tasks = column![].spacing(8);
        for entry in &self.entries {
            if self.filter == Filter::All || (self.filter == Filter::Done) == entry.done {
                tasks = tasks.push(self.task_row(entry));
            }
        }
        if match self.filter {
            Filter::All => total == 0,
            Filter::Done => done == 0,
            Filter::Open => done == total,
        } {
            let hint = match self.filter {
                Filter::All => "Add your first task above.",
                Filter::Open => "No open tasks.",
                Filter::Done => "Completed tasks will appear here.",
            };
            tasks = tasks.push(
                container(text(hint).color(color!(0x50675f)))
                    .center_x(Fill)
                    .padding(30),
            );
        }
        let status = match &self.error {
            Some(error) => text(format!("Reopen the app to check the last change. {error}"))
                .color(color!(0xac3042)),
            None if self.saving => text("Saving…"),
            None if self.location == "Temporary" => text("Temporary list  /  Cleared on exit"),
            None => text(format!(
                "{} list  /  Saved locally with Vitreon",
                self.location
            )),
        };
        let content = column![
            header,
            progress_bar(0.0..=total.max(1) as f32, done as f32)
                .length(Fill)
                .girth(5),
            input,
            filters,
            scrollable(tasks.padding(iced::Padding::new(0.).right(12))).height(Fill),
            status.size(14)
        ]
        .spacing(18);
        container(content)
            .max_width(800)
            .padding(26)
            .center_x(Fill)
            .into()
    }

    fn task_row<'a>(&'a self, task: &'a Entry) -> Element<'a, Message> {
        let id = task.id;
        let cancel = || {
            button("Cancel")
                .style(button::text)
                .on_press(Message::Cancel)
        };
        let title = || {
            text(&task.title).width(Fill).color(if task.done {
                color!(0x60796e)
            } else {
                color!(0x192f2a)
            })
        };
        let line = match &self.action {
            Some(Action::Edit(selected, value)) if *selected == id => {
                let save = (!value.trim().is_empty()).then_some(Message::Save);
                row![
                    text_input("Task name", value)
                        .id("edit")
                        .padding(6)
                        .on_input(Message::Rename)
                        .on_submit_maybe(save.clone()),
                    button("Save").on_press_maybe(save),
                    cancel()
                ]
            }
            Some(Action::Confirm(selected)) if *selected == id => row![
                title(),
                button("Confirm delete")
                    .style(button::danger)
                    .on_press(Message::Delete(id)),
                cancel()
            ],
            _ => row![
                checkbox(task.done).on_toggle(move |value| Message::Toggle(id, value)),
                title(),
                button("Edit")
                    .style(button::text)
                    .on_press(Message::Edit(id)),
                button("Delete")
                    .style(button::text)
                    .on_press(Message::Confirm(id))
            ],
        };
        container(line.spacing(10).align_y(Center))
            .padding([10, 14])
            .width(Fill)
            .style(|_| container::background(iced::Color::WHITE).border(border::rounded(10)))
            .into()
    }
}

#[cfg(test)]
mod tests;
