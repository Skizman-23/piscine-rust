use std::path::Path;
use std::fs;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
let mut data=fs::read_to_string(path).unwrap_or_default();
data.push_str(content);
fs::write(path,data).unwrap();
}
