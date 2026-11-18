pub fn nbr_function(c: i32) -> (i32, f64, f64) {
  (c,(c as f64).exp(),(c.abs() as f64).ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut numbers=vec![];
    for el in a.chars(){
        if el !=' '{
        let num:i32=el.to_string().parse().unwrap();
        numbers.push((num as f64).exp());
        }
    }
    let mut result=String::from("");
    for el in numbers{
        for ch in el.to_string().chars(){
            result.push(ch);
        }
        result.push(' ');
    }
    result.pop();
    (a,result)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut result=vec![];
    for elment in &b{
        result.push((*elment as f64).ln());
    }
    (b,result)
}