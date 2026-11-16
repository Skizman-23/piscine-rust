use std::io;

fn main()->io::Result<()>{
let sentence="I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
let mut count=0;
let input=String::from("");

loop{
println!("{}",sentence);
io::stdout.flush()?;
io::stdin.read_lines(&mut input)?;
count+=1;
if input=="e"{
break;
}
}
println!("Number of trials: {}", count);
    Ok(())
}