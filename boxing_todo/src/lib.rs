mod err;

pub use err::{ParseErr, ReadErr};
use std::{error::Error, fs};

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = fs::read_to_string(path).map_err(|e| ReadErr { child_err: Box::new(e) })?;

        let parsed = json::parse(&content).map_err(|e| ParseErr::Malformed(Box::new(e)))?;

        let title = parsed["title"].as_str().unwrap_or_default().to_string();
        let mut tasks = Vec::new();
        for item in parsed["tasks"].members() {
            tasks.push(Task {
                id: item["id"].as_u32().unwrap_or(0),
                description: item["description"].as_str().unwrap_or_default().to_string(),
                level: item["level"].as_u32().unwrap_or(0),
            });
        }
        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }
        Ok(TodoList { title, tasks })
    }
}