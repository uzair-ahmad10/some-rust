/*
A method is like a function, but it's defined inside a struct (or enum/trait) and its first parameter is always self (the instance it's called on).
- You can give a method the same name as a field. Rust distinguishes them by parentheses:
- A method that just returns a field is called a getter. Useful for making a field private but readable publicly.
- Functions inside impl that don't take self are called associated functions. They don't need an instance — often used as constructors.

*/
#[derive(Debug)]
struct Rectangle{
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) ->u32{ // self =  struct instance
        self.width * self.height
    }

    fn factor_field(&mut self, factor: u32){
        self.height*= factor;
        self.width*= factor;
    }

    fn more_params(&self, other: &Rectangle) -> bool{
        self.width > other.height && self.height > self. width 
    }

    fn square(size: u32) -> Self {   // Self = Rectangle
        Self { width: size, height: size }
    }
}


fn main(){
    let rect = Rectangle{
        width: 32,
        height: 12,
    };

    println!("Area of Rectangle: {}", {rect.area()});

    let r1 = Rectangle { width: 30, height: 50 };
    let r2 = Rectangle { width: 10, height: 40 };

    println!("{}", r1.more_params(&r2));  
    println!("{}", r2.more_params(&r1));

    let square = Rectangle::square(2);
    println!("Square: {square:#?}");
}