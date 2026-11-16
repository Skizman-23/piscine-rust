pub fn fahrenheit_to_celsius(f: f64) -> f64 {
  let mut result:f64=0.0;
  result=5.0/9.0*(f-32.0);
  result
}

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
  let mut result:f64=0.0;
  result=(c*(9.0/5.0))+32.0;
  result
}