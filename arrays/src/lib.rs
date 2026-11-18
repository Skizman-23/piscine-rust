pub fn sum(a:&[i32]) -> i32 {
  let mut result=0;
  for element in a{
    result+=*element;
  }
  result
}

pub fn thirtytwo_tens() -> [i32; 32] {
    [10;32]
}

