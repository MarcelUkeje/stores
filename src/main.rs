use dioxus::prelude::*;
use std::collections::HashMap;

mod state;
use state::*;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let store = use_store(|| {
        let mut scores = HashMap::new();
        scores.insert("Alice".into(), 0);
        scores.insert("Bob".into(), 0);

        AppState {
            tasks: vec![
                Task { title: "Learn Stores".into(), done: false },
                Task { title: "Stop Overthinking".into(), done: false },
            ],
            scores,
        }
    });

    rsx! {
        h1 { "Stores & Collections (Dioxus 0.7)" }

        TaskList { store: store.clone() }
        ScoreBoard { store: store.clone() }
    }
}

#[component]
fn TaskList(store: Store<AppState>) -> Element {
    let tasks = store.read().tasks.clone();

    rsx! {
        h2 { "Tasks" }
        ul {
            for (i , task) in tasks.iter().enumerate() {
                li { key: "{i}",
                    input {
                        r#type: "checkbox",
                        checked: task.done,
                        onclick: move |_| {
                            let current = store.read().tasks[i].done;
                            // read guard drops here
                            // Step 2: write after
                            store.write().tasks[i].done = !current;
                        },
                    }
                    "{task.title}"
                }
            }
        }
    }
}

#[component]
fn ScoreBoard(store: Store<AppState>) -> Element {
    let scores = store.read().scores.clone();

    rsx! {
        h2 { "Scores" }
        ul {
            for (name , score) in scores.into_iter() {
                li { key: "{name}",
                    "{name}: {score}"
                    button {
                        onclick: move |_| {
                            let current = *store.read().scores.get(&name).unwrap();
                            store.write().scores.insert(name.clone(), current + 1);
                        },
                        " +1 "
                    }
                }
            }
        }
    }
}