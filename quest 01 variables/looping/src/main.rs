use std::io;
fn main(){
let sentence="I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
let mut count=0;
let mut input=String::from("");

loop{
println!("{}",sentence);
input.clear();
io::stdin().read_line(&mut input);
count+=1;
if input.trim()=="The letter e"{
break;
}
}
println!("Number of trials: {}", count);
}