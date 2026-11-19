pub fn capitalize_first(input: &str) -> String {
    let mut result=String::from("");
    for (i,ch) in input.chars().enumerate(){
        if i==0{
            result.push(ch.to_ascii_uppercase());
        }else{
            result.push(ch);
        }
    }
    result
}

pub fn title_case(input: &str) -> String {
    let mut result=String::from("");
    let  mut i=0;
    let charf:Vec<char>=input.chars().collect();
    while i<charf.len(){
        if i==0||charf[i-1]==' '||charf[i-1].is_whitespace(){
            result.push(charf[i].to_ascii_uppercase());
        }else{
            result.push(charf[i]);
        }
        i+=1;
    }
    result
}

pub fn change_case(input: &str) -> String {
    let mut result=String::from("");
for ch in input.chars(){
    if ch.is_ascii_uppercase(){
        result.push(ch.to_ascii_lowercase());
    }else if ch.is_ascii_lowercase(){
        result.push(ch.to_ascii_uppercase());
    }else{
        result.push(ch);
    }
}
result
}