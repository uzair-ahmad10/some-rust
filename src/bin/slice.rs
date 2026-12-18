/*
A slice is a reference to a contiguous portion of a collection (like a String or array). It doesn't own the data — it just views part of it.

A string slice looks like &s[start..end]:
    start = first index (inclusive)
    end = one past the last index (exclusive)
-  Prefer &str over &String in function parameters — it's more flexible.
Also works in Array and other collections.


*/

fn main(){

    // string
    let  x: String = String::from("Hello, world!");
    let slice_string = &x[0..6];
    let len_string = x.len();
    println!("Slice from starting to specific index: {slice_string}");
    println!("Slice from specific index to end: {len_string}");

    // array with type annotation.
    let array: [i32; 6] = [1,2,3,4,5,6];
    let _arr = [4; 5];
    let start_slice = &array[0..3];

    for item in start_slice{
        println!("Array slice: {item}");
    }
}