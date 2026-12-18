fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Cannot divide by zero".to_string());
    }

    Ok(a / b)
}

// It works like unwrap(), but lets you provide a meaningful panic message.

fn main() {
    let result = divide(10, 2);

    match result {
        Ok(value) => {
            println!("Result: {}", value);
        }

        Err(error) => {
            println!("Error: {}", error);
        }
    }

    // instead of using the match we can use unwrap().
    // let result = divide(10,12).unwrap();
}