pub fn score(letter:&str)->u64{
let mut count=0;
let one="AEIOULNRST";
let tows="DG";
let three="BCMP";
let four="FHVWY";
let five="K";
let eight="JX";
let ten="QZ";
for ch in letter.chars(){
    if  one.contains(ch.to_ascii_uppercase()){
        count+=1;
    }else if  tows.contains(ch.to_ascii_uppercase()){
        count+=2;
    }else if  three.contains(ch.to_ascii_uppercase()){
        count+=3;
    }else if  four.contains(ch.to_ascii_uppercase()){
        count+=4;
    }else if five.contains(ch.to_ascii_uppercase()){
        count+=5;
    }else if eight.contains(ch.to_ascii_uppercase()){
        count+=8;
    }else if ten.contains(ch.to_ascii_uppercase()){
        count+=10;
    }
}
count
}
