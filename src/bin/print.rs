fn main() {

    print!("This print does not include any new line."); // print!: Not include new line but 
    println!("Hello, world!"); // println!: Inlcude the new line after the string or statement content.
    println!("{0}, this is {1}. {1}, this is {0}", "Bob", "Alice"); // we can also show the place variable positions.
    println!("Name: {Name}\nCourse: {Course}\nInstructor: {Instructor} ",Name="Zaid Khan", Course="Artificial Intelligence", Instructor="Nasir Umer"); // Can also initialize the variables in the print function.
}
