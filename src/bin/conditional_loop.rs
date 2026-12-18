/*
    if - else condition
Loops:  loop, while, for.
    i) loop: Until break → exit the loop entirely. continue → skip the rest of this iteration, jump to the next.




*/

fn lop() -> i32{
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;    // exit loop and return this value
        }
    };

    println!("The result is {result}");

    return result;
}


fn loop_label() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;                // breaks inner loop only
            }
            if count == 2 {
                break 'counting_up;   // breaks the OUTER labeled loop
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}

fn main(){
    let mut num: bool = true;

    let number = if num {5} else {6};

    println!("Number: {number}");

    let number = lop();
    println!("Number: {number:?}");
    loop_label();

    let mut n = 0;

    while num {
        if n == 3{
         num = false;
        }
        println!("Hello");
        n = n + 1;
    }

    for i in (1..5).rev(){
        println!("Number: {i}");
    }
}