use std::collections::HashMap;
use std::iter::FromIterator;
pub fn bigger(h: HashMap<&str, i32>) -> i32 {
let mut big=0;
for &elment in h.values(){
    if elment>big{
        big=elment
    }
}
big
}

