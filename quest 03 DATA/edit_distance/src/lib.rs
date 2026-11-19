
pub fn edit_distance(source: &str, target: &str) -> usize {
if source.is_empty(){
  return  target.len();
}
if target.is_empty(){
   return source.len();
}
if source.chars().next()==target.chars().next(){
 return   edit_distance(&source[1..],&target[1..]);
}
let insert=edit_distance(source,&target[1..]);
let delet=edit_distance(&source[1..],target);
let replace=edit_distance(&source[1..],&target[1..]);
1+insert.min(delet).min(replace)
}