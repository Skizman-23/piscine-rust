#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> ThrowObject {
        ThrowObject {
            actual_position: init_position.clone(),
            actual_velocity: init_velocity.clone(),
            init_position,
            init_velocity,
            time: 0.0,
        }
    }
}

impl Iterator for ThrowObject {
    type Item = ThrowObject;

    fn next(&mut self) -> Option<Self::Item> {
        self.time += 1.0;

        let x = self.init_position.x + self.init_velocity.x * self.time;
        let y = self.init_position.y + self.init_velocity.y * self.time
            - 0.5 * 9.8 * self.time * self.time;

        if y <= 0.0 {
            return None;
        }

        let vx = self.init_velocity.x;
        let vy = self.init_velocity.y - 9.8 * self.time;

        self.actual_position = Object {
            x: (x * 10.0).round() / 10.0,
            y: (y * 10.0).round() / 10.0,
        };
        self.actual_velocity = Object {
            x: (vx * 10.0).round() / 10.0,
            y: (vy * 10.0).round() / 10.0,
        };

        Some(self.clone())
    }
}