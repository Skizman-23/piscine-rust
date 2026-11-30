const ONES:[&str;20]=["zero","one","two","three","four","five","six","seven","eight","nine","ten",
"elven","twelve","thrteen","fourteen","fifteen","sixteen","seventeen","eaithteen","nineteen",
];
const TENS:[&str;10]=["","","twenty","thirty","forty","fifty","sixty","seventy","eaithty","ninety"];

pub fn blow_100(n:usize)->String{
    if n<20{
        return ONES[n].to_string();
    }else if n%10==0{
        return  TENS[n/10].to_string();
    }else{
        format!("{}-{}",TENS[n/10],ONES[n%10])
    }
}
pub fn blow_1000(n:usize)->String{
    if n<100{
        return blow_100(n);
    }else if n%100==0{
        format!("{} hundred",blow_100(n/100))
    }else{
        format!("{} hundred {}",blow_100(n/100),blow_100(n%100))
    }
}
pub fn spell(n: u64) -> String {
   if n==0{
    return "zero".to_string();
   }
   let n= n as usize;
   if n==1000000{
    return "one million".to_string();
   }
   if n<1000{
    format!("{}",blow_1000(n))
   }else if n%1000==0{
    format!("{} thousand",blow_1000(n/1000))
   }else{
    format!("{} thousand {}",blow_1000(n/1000),blow_1000(n%1000))
   }
}