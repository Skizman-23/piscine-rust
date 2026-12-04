use chrono::{DateTime, Datelike};
use std::collections::HashMap;

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    for commit in data.members() {
        let text = commit["commit"]["author"]["date"].as_str().unwrap();
        let date = DateTime::parse_from_rfc3339(text).unwrap();
        let week = date.iso_week();
        let name = format!("{}-W{}", week.year(), week.week());
        let count = map.entry(name).or_insert(0);
        *count += 1;
    }
    map
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    for commit in data.members() {
        let login = commit["author"]["login"].as_str();
        if let Some(name) = login {
            let count = map.entry(name.to_string()).or_insert(0);
            *count += 1;
        }
    }

    map
}
