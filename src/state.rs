use std::collections::HashMap;

#[derive(Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

#[derive(Clone)]
pub struct AppState {
    pub tasks: Vec<Task>,
    pub scores: HashMap<String, i32>,
}