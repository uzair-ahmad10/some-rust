/*
Type Casting: converting a value from one data type to another. Unlike languages like C or JavaScript, Rust never does implicit type conversions—you always have to be explicit so you never lose precision or hit silent overflow bugs by accident.

    - The as keyword converts between primitive types like integers, floats, bool, and char. It is fast and concise, but it will silently truncate or wrap if the target type is too small.

    - For conversions that can never fail or lose data (like widening u8 to u32, or &str to String), use From::from() or .into().

    - When a conversion might fail (like shrinking i32 to i8), use TryFrom or TryInto. They return a Result (Ok or Err) instead of silently corrupting your data.

*/

use::std::any::type_name_of_val;

fn main(){

    // Using "as" keyword
    let y: i32 = 1000;
    let x = y as i8; // Truncates silently! 1000 doesn't fit in i8 (-128..127)
    println!("Truncaated: {x}"); // prints -24

    // Using the from or into
    let small: u8 = 123;
    let large = u32::from(small);
    println!("The type of large: {}", {type_name_of_val(&large)}); 

    // try_from and try_into
    // 100 fits inside an i8 (range: -128 to 127)
    let ok = i8::try_from(100);
    println!("{ok:?}"); // Ok(100)
    // 500 is too big for an i8!
    let bad = i8::try_from(500);
    println!("{bad:?}"); // Err(TryFromIntError(()))
    // Same thing using TryInto:
    let also_ok: Result<i8, _> = 50.try_into();
    let yes = {also_ok.expect("Number was out of range.")};
    println!("{yes}"); // Ok(50)
}