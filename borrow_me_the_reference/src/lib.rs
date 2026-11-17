pub fn delete_and_backspace(s: &mut String) {
    let mut result=String::from("");
    let mut i=0;
    for ch in s.chars(){
        if ch=='-'{
            result.pop();
        }else if ch=='+'{
            i+=1;
        }else if i>0{
            i-=1;
        }else{
            result.push(ch);
        }
    }
    *s=result;
}

pub fn do_operations(v: &mut [String]) {
for elment in v{
    let op=if elment.contains('+'){'+'}else{'-'};
    let ps:Vec<&str>=elment.split(op).collect();
    let a:i32=ps[0].parse().unwrap();
    let b:i32=ps[1].parse().unwrap();
    *elment=match op{
        '-'=>a-b,
        _=>a+b,
    }.to_string();
}
}
