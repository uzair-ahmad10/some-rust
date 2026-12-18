/*
A struct groups related data together, with named fields. It's like a form with labeled boxes — each field has a name and a type.
- Tuple: values in order, accessed by index (.0, .1)
- Struct: values with names, accessed by name (.email, .username)
- Modify — requires the whole instance to be mut. You cannot update just one field, it's all or nothing.
- A tuple struct = a tuple with a name, but no field names.
- Structs usually own their data (use String, not &str)

*/

// Defining the struct.
struct  User  {
    active: bool,
    username: String,
    email: String,
    signin_count: u64

}

fn build_struct(email:String, username: String)-> User{
    User{
        active: false,
        username,
        email,
        signin_count: 6
    }
}

struct  Point(u32, u32, u32);
struct Color(u32, u32, u32);

struct AlwaysEqual;


fn main(){


   // Creating an Instance
    let mut user1 = User{
        active: true,
        username: String::from("username"),
        email: String::from("user@gmail.com"),
        signin_count: 2,
    };

    // Access with dot notation
    let email = user1.email;
    println!("Email: {email}");

    // updating one field.
    user1.email = String::from("anotheremail@example.com");

    let user2: User = build_struct(String::from("user@example.com"),String::from("user"));

    let user3: User = User{
        email: String::from("userexample@example.com"),
        username: String::from("anonymous"),
        ..user2

    };

    println!("Email: {0}", user3.email);
    println!("Username: {0}", user3.username);
    println!("Active: {0}", user3.active);
    println!("Signin Count: {0}", user3.signin_count);

    let black = Color(0,0,0);
    let point = Point(0,0,0);

    // accessing by index
    let black_value = black.0;
    println!("Black Value: {black_value}");

    // destructuring
    let Point(x, y, z) = point;
    let subject = AlwaysEqual;

}