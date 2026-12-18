// Variables and Mutability. 

// Any variable declared with 'let' keyword is immutable i.e. value of variable cannot be changed.
// Any variable declared with 'let mut' keyword is mutable i.e. value of variable can be changed.
// Shadowing is re-declaring a variable with the same name using let again. The new variable "covers up" (shadows) the old one.



fn main() {
    const CONSTANT: i32 = 5;

    let x = 4;
    println!("Initial x: {x}"); // Reading x prevents the warning

    let x = 7; // Shadowing the old x variable

    if CONSTANT == 5 {
        let x = 12;
        println!("Inner value of x: {x}");
    }

    let mut y = 6;
    println!("Initial y: {y}");
    y = 10; 

    println!("Value of x: {x}");
    println!("Value of y: {y}");
}
