// Two types of datatypes
//  1) Scalar
//      i) Integer -> i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, usize, isize
//      ii) Float -> f32, f64(default)
//  2) Compound
//      i) Array - An array holds multiple values of the SAME type, with a fixed length.
//      ii) Tuple - A tuple groups values of different types together. Length is fixed (can't grow/shrink).
// An empty tuple is called unit — written (). It means "no value." Functions that return nothing return ().
fn main(){

    println!("*************************** Integers **************************");
    let x: i32 = 4;
    println!("Integer of 32 bits: {x}");
    println!("Decimal: {decimal}", decimal=90_000);
    println!("Hexadecimal: {hex}", hex=0xffff);
    println!("Octal: {oct}", oct=0o77);
    println!("Binary: {bi}", bi=0b1100);

    println!("*********************** Float *****************************");
    println!("Float f32: {f32}", f32=12.21);
    println!("Float f64: {f64}", f64=15.21);

    println!("********************* Arithmetic Operations *******************");
     let sum = 5 + 10;              // 15
    let difference = 95.5 - 4.3;   // 91.2
    let product = 4 * 30;          // 120
    let quotient = 56.7 / 32.2;    // ~1.76
    let truncated = -5 / 3;        // -1  (integer division!)
    let remainder = 43 % 5;        // 3

    println!("{sum}, {difference}, {product}, {quotient}, {truncated}, {remainder}");

    println!("****************** Boolean *****************");
    let boolean: bool = false;
    println!("Boolean: {boolean}");

    println!("**************************** Character ******************************");
    let character: char = 'Z'; // Use single quote not double.
    println!("Character: {character}");

    println!("************************ Tuple ****************************");
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    println!("{tup:?}");
    let (_x, y, _z) = tup; // destructuring.....
    println!("y is: {y}");
    println!("{} {} {}", tup.0, tup.1, tup.2); //accessing through indexing

    println!("************************ Array ****************************");
    let arr: [i32; 5] = [1,2,3,4,5];
    let array= [3; 5];
    println!("{arr:?}");
    println!("{array:?}");

    let a = [1, 2, 3, 4, 5];
    let element = a[1];   // index 10, but length is 5
    println!("{element}");


}