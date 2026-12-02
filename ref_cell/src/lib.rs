use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    value: Cell<usize>,
    max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Tracker {
        Tracker {
            messages: RefCell::new(Vec::new()),
            value: Cell::new(0),
            max,
        }
    }
    pub fn set_value(&self, v: &Rc<i32>) {
        let count = Rc::strong_count(v);
        let porsontag = count * 100 / self.max;

        if count > self.max {
            self.messages.borrow_mut().push("Error: You can't go over your quota!".to_string());
        } else {
            self.value.set(count);
            if porsontag > 70 {
                self.messages.borrow_mut().push(format!("Warning: You have used up over {}% of your quota!",porsontag));
            }
        }
    }
    pub fn peek(&self, v: &Rc<i32>) {
        let porsontag = Rc::strong_count(v) * 100 / self.max;
        self.messages.borrow_mut().push(format!("Info: This value would use {}% of your quota",porsontag));
    }
}