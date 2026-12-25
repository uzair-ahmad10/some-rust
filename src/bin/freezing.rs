/*
Freezing: In Rust, freezing means a value temporarily becomes read-only (immutable) while a shared reference (&T) is borrowing it.
    - A mut variable becomes temporarily read-only while a & reference is active.
    - Pushing to a Vec can reallocate its memory on the heap, which would leave first pointing to        garbage memory.
    - If you want to control exactly when a variable unfreezes, wrapping the borrow in { ... } forces it to end at the closing brace.
*/

fn print_length(text: &String){
    println!("Length: {{text.len()}}");
}

fn main(){
    // Using Simple varables
    let mut count = 10;
    let r1 = &count; // `count` is frozen here
    let r2 = &count; // Multiple shared borrows are allowed
    // count = 20; // Compile error: cannot assign to `count` because it is borrowed
    println!("{r1} and {r2}");
    // Last use of `r1` and `r2` was above, so `count` unfreezes!
    count = 20; // Works
    println!("Now count is {count}");

    // Using Vectors
    let mut vector: Vec<u8> = vec![1;7];
    let first = &vector[0];
    // vector.push(4); compiler gives error
    println!("First: {first}");
    vector.push(6); // now you can push because no longer used by any variable that borrowed the value.
    println!("{vector:?}");

    // Using functions
    let mut text = String::from("hello");
    print_length(&text); // text is frozen during this call.
    text.push_str(", world!"); // Unfrozen immediately after `print_len` returns
    println!("{text}"); 

    // Using blocks
    let mut name = String::from("John");
    {
        let n = &name; // name is freezed here 
        println!("Length: {{n.len()}}");
    } // unfreeze after this line of code
    name.push_str(" Doe");
    println!("{name}");
}