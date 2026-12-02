pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut result: Vec<Box<u32>> = vec![];
    let words: Vec<&str> = s.split(' ').collect();
    for elment in words {
       let k=elment.contains("k");
       let clean=elment.replace('k',"");
       let num:f64=clean.parse().unwrap();
       if k{
        result.push(Box::new((num*1000.0)as u32));
       }else{
        result.push(Box::new((num)as u32));
       }
    }
    result
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
let mut result:Vec<u32>=vec![];
for elment in a{
  result.push(*elment);
}
result
}