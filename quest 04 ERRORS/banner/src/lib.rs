use std::{collections::HashMap, num::ParseFloatError};

pub struct Flag {
    pub short_hand: String,
    pub long_hand: String,
    pub desc: String,
}

impl Flag {
    pub fn opt_flag(name: &str, d: &str) -> Self {
        Self {
            short_hand: format!("-{}", name.chars().next().unwrap()),
            long_hand: format!("--{}", name),
            desc: d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        self.flags.insert(flag.short_hand, func);
        self.flags.insert(flag.long_hand, func);
    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        let func = match self.flags.get(input) {
            Some(func) => func,
            None => return Err("Flag not found".to_string()),
        };

        if argv.len() < 2 {
            return Err("Missing arguments".to_string());
        }

        match func(argv[0], argv[1]) {
            Ok(value) => Ok(value),
            Err(error) => Err(error.to_string()),
        }
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let first: f64 = a.parse()?;
    let second: f64 = b.parse()?;
    let result: f64 = first / second;
    Ok(result.to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let first: f64 = a.parse()?;
    let second: f64 = b.parse()?;
    let result: f64 = first % second;
    Ok(result.to_string())
}
