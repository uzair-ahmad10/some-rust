/*
    Think of an enum as a "choose one from a list" type. While a struct lets you group multiple fields together (like a Rectangle has width AND height), an enum says a value is exactly one of several possible variants.

*/
#[derive(Debug)]
enum IpAddressKind {
    V4,
    V6, // will act like contructor function
}

enum Shape {
    Circle,
    Triangle,
    Rectangle
}

fn route(ip_kind: IpAddressKind){
    if matches!(ip_kind, IpAddressKind::V4) {
        println!("IP Address Version: V4");
    }else {
        print!("IP Address Version: V6");
    }
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

enum Messag {
    Quit,
    Write(String),
}

impl Messag {
    fn call(&self) {
        println!("Message method called!");
    }
}

enum Option<T> {
    Some(T),
    None,
}

fn main(){

    let four = IpAddressKind::V4;
    let six = IpAddressKind::V6;

    let circle = Shape::Circle;

    route(four);

     let msg1 = Message::Quit;

    let msg2 = Message::Move {
        x: 10,
        y: 20,
    };

    let msg3 = Message::Write(
        String::from("Hello Rust")
    );

    let msg4 = Message::ChangeColor(255, 0, 0);

     let msg = Messag::Write(
        String::from("Hello Rust")
    );

    msg.call();

    let some_number = Some(5);
    let some_char = Some('e');
    let absent_number: Option<i32> = Option::None;


}