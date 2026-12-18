/*
Match: Checks a value and decides what code should run based on that value.
Match Arm: Simply one condition and the code that runs when that condition matches.
Exhaustive: Means handling every possible case.

- Rust checks that you haven't forgotten any possible case in a match expression.
- You can also use _ to cover all remaining cases.
- Variable Binding: Captures the value using th
*/


fn main(){
    let number = 3;

    match number {
        1 => println!("You entered one penny"),
        2 => println!("You entered two penny"),
        3 => println!("You enteres three penny"),
        4 => println!("You entered four penny"),
        _ => println!("You entered something else")
    }

    let light = true;

    match light {
        true => print!("Light On"),
        false => println!("False off")
    }

    let num = 10;
     
    match num {
       1 => println!("Number one"),
       other => println!("Print the value: {other}") // Captures and stores the matched value in a variable
    }

    let n = Some(34);

    match n {
        Some(_) => println!("Number"),
        None => println!("None")
        
    }





}