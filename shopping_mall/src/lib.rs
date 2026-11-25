pub mod mall;
pub use mall::*;
use std::collections::HashMap;

pub fn biggest_store(mall: &Mall) -> (&str, &Store) {
    let mut best_name = "";
    let mut best_store: Option<&Store> = None;

    for floor in mall.floors.values() {
        for (name, store) in &floor.stores {
            if best_store.is_none() || store.square_meters > best_store.unwrap().square_meters {
                best_name = name;
                best_store = Some(store);
            }
        }
    }

    (best_name, best_store.unwrap())
}

pub fn highest_paid_employee(mall: &Mall) -> Vec<(&str, &Employee)> {
    let mut max_salary = 0.0;

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for emp in store.employees.values() {
                if emp.salary > max_salary {
                    max_salary = emp.salary;
                }
            }
        }
    }

    let mut result = Vec::new();
    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for (name, emp) in &store.employees {
                if (emp.salary - max_salary).abs() < 1e-9 {
                    result.push((name.as_str(), emp));
                }
            }
        }
    }

    result
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
    let mut count = mall.guards.len();

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            count += store.employees.len();
        }
    }

    count
}

pub fn check_for_securities(mall: &mut Mall, guards: HashMap<String, Guard>) {
    let mut total_area = 0;
    for floor in mall.floors.values() {
        total_area += floor.size_limit;
    }

    let needed = (total_area / 200) as usize;

    for (name, guard) in guards {
        if mall.guards.len() >= needed {
            break;
        }
        mall.hire_guard(name, guard);
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for emp in store.employees.values_mut() {
                let hours = emp.working_hours.1 - emp.working_hours.0;
                let amount = emp.salary * 0.1;

                if hours >= 10 {
                    emp.raise(amount);
                } else {
                    emp.cut(amount);
                }
            }
        }
    }
}