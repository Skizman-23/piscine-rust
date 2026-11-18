use std::collections::HashMap;
pub fn word_frequency_counter<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
let mut result=HashMap::new();
for word in words{
    if !word.is_empty(){
        *result.entry(*word).or_insert(0)+=1;
    }
}
result
}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    let mut  count=0;
    for _ in frequency_count.values(){
        count+=1;
    } 
    count
}
