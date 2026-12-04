use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
	type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
				use Antigen::*;
        use RhFactor::*;
        match s {
            "A+" => Ok(BloodType { antigen: A, rh_factor: Positive }),
            "A-" => Ok(BloodType { antigen: A, rh_factor: Negative }),
            "B+" => Ok(BloodType { antigen: B, rh_factor: Positive }),
            "B-" => Ok(BloodType { antigen: B, rh_factor: Negative }),
            "AB+" => Ok(BloodType { antigen: AB, rh_factor: Positive }),
            "AB-" => Ok(BloodType { antigen: AB, rh_factor: Negative }),
            "O+" => Ok(BloodType { antigen: O, rh_factor: Positive }),
            "O-" => Ok(BloodType { antigen: O, rh_factor: Negative }),
            _ => Err(()),
        }
    }
}

impl fmt::Debug for BloodType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let antigen_str = match self.antigen {
            Antigen::A => "A",
            Antigen::B => "B",
            Antigen::AB => "AB",
            Antigen::O => "O",
        };
        let rh_str = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen_str, rh_str)
	}
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_ok = other.antigen == Antigen::O
            || self.antigen == Antigen::AB
            || self.antigen == other.antigen;

        let rh_ok = other.rh_factor == RhFactor::Negative
            || self.rh_factor == RhFactor::Positive;

        antigen_ok && rh_ok
    }

    pub fn donors(self) -> Vec<Self> {
        all_types().into_iter().filter(|&b| self.can_receive_from(b)).collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        all_types().into_iter().filter(|&b| b.can_receive_from(self)).collect()
    }
}
fn all_types() -> Vec<BloodType> {
    let mut list = Vec::new();
    for antigen in [Antigen::A, Antigen::AB, Antigen::B, Antigen::O] {
        for rh_factor in [RhFactor::Positive, RhFactor::Negative] {
            list.push(BloodType { antigen, rh_factor });
        }
    }
    list
}
