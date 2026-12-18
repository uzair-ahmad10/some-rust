/*
Rust has match for handling multiple patterns, but sometimes you only care about one pattern. Writing a full match feels too verbose.
if let is a shortcut: "If this value matches this pattern, do something. Otherwise, ignore it (or do something else)."
*/

fn main(){
    let some_value = Some(5);

    if let Some(x) = some_value{
        println!("Used value {x}");
    }

    if let Some(x) = some_value{
        println!("Value: {x}");
    } else {
        println!("None");
    }

    let config: Option<String> = None;

    if let Some(conf) = config {
        print!("Config: {conf}");
    }else {
        print!("None");
    }
}

