#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Light {
	pub alias: String,
	pub brightness: u8,
}

impl Light {
	pub fn new(alias: &str) -> Self {
        Light{
        alias:alias.to_string(),
        brightness:0,
        }
	}
}

pub fn change_brightness(lights: &mut [Light], alias: &str, value: u8) {
for elment in lights{
    if elment.alias==alias{
        elment.brightness=value
    }
}
}