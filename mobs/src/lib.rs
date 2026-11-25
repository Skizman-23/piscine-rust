pub mod boss;
pub mod members;

pub use boss::Boss;
pub use members::{Member, Role};
use std::collections::{HashMap, HashSet};
#[derive(Debug, Clone, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}
impl Mob{
  pub fn power(&self)->u32{
    self.members.values().map(|m| match m.role{
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
    }).sum()
  }

  pub fn recruit(&mut self, (name, age): (&str, u32)) {
        self.members.insert(
            name.to_string(),
            Member { role: Role::Associate, age },
        );
  }

  pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let taken = amount.min(target.wealth);
        target.wealth -= taken;
        self.wealth += taken;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        if !mobs.iter().any(|m| m.cities.contains(&city)) {
            self.cities.insert(city);
        }
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let self_loses = self.power() <= other.power();
        let (loser, winner) = if self_loses {
            (&mut *self, &mut *other)
        } else {
            (&mut *other, &mut *self)
        };

        if let Some(min_age) = loser.members.values().map(|m| m.age).min() {
            loser.members.retain(|_, m| m.age != min_age);
        }

        if loser.members.is_empty() {
            winner.wealth += loser.wealth;
            loser.wealth = 0;
            winner.cities.extend(loser.cities.drain());
        }
    }
}