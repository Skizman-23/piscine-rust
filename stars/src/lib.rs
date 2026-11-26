pub fn stars(n: u32) -> String {
let num=n as usize;
return "*".to_string().repeat(num.pow(2));
}
