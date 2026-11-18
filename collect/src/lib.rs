pub fn bubble_sort(arr: &mut [i32]) {
    for key in 0..arr.len(){
        let mut j=key;
        while j>0&&arr[j]<arr[j-1]{
            arr.swap(j,j-1);
            j-=1;
        }
    }
}