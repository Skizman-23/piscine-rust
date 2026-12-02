#[derive(Debug, PartialEq,Clone,Copy)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(role:&str)->Self{
        match role{
            "CEO"=>Role::CEO,
            "Manager"=>Role::Manager,
            _=>Role::Worker,
        }
    }
}

#[derive(Debug)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>; // Complete type alias

#[derive(Debug)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
       WorkEnvironment{
        grade:None,
       }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        let current=self.grade.take();
        self.grade=Some(Box::new(Worker{
            name:name.to_string(),
            role:Role::from(role),
            next:current,
        }))
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        let first=self.grade.take()?;
        self.grade=first.next;
        Some(first.name)
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
    let p = self.grade.as_ref()?;
    Some((p.name.clone(), p.role))
    }
}