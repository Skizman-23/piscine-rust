pub fn number_logic(num: u32) -> bool {
let charf:Vec<char>=num.to_string().chars().collect();
let mut numbers:Vec<u32>=vec![];
let mut total=0;
let mut i=0;
for ch in charf{
  numbers.push(ch.to_string().parse().unwrap());
}
while i<numbers.len(){
  total += numbers[i].pow(numbers.len() as u32);
  i+=1;
}
if total==num{
  return true;
}
false
}
