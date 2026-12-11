pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    if arr.len() < 2 {
        return Vec::new();
    }

    (0..arr.len())
        .map(|i| arr[..i].iter().chain(&arr[i + 1..]).product::<usize>())
        .collect()
}