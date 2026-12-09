pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    (0..arr.len())
        .map(|i| arr[..i].iter().chain(&arr[i + 1..]).product())
        .collect()
}