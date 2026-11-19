pub fn mean(list: &[i32]) -> f64 {
    let mut result=0.0;
    for &elment in list{
        result+=elment as f64;
    }
    let ln=list.len();
    result / ln as f64
}

pub fn median(list: &[i32]) -> i32 {
let mut arr=list.to_vec();
arr.sort();
let middel=arr.len()/2;
if arr.len()%2==0{
    return (arr[middel]+arr[middel-1])/2;
}
arr[middel]
}

use std::collections::HashMap;
pub fn mode(list: &[i32]) -> i32 {
let mut result=HashMap::new();
    for &element in list{
    *result.entry(element).or_insert(0)+=1;
    }
*result.iter().max_by_key(|e| e.1).unwrap().0
}