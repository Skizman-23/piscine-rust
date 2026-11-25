
pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut tatal_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut tatal_fats = 0.0;
    let mut total_calo = 0.0;

    for food in foods {
        tatal_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
        tatal_fats += food.fats * food.nbr_of_portions;

        let calo = food.calories.1.trim_end_matches("kcal").parse::<f64>().unwrap();

        total_calo += calo * food.nbr_of_portions;
    }

    json::object! {
        "cals": (total_calo * 100.0).round() / 100.0,
        "carbs": (tatal_carbs * 100.0).round() / 100.0,
        "proteins": (total_proteins * 100.0).round() / 100.0,
        "fats": (tatal_fats * 100.0).round() / 100.0,
    }
}
