/* Functions are named blocks of reusable code. 
    Declared with fn keyword and use snake case. Order does not matter.

    Term	    Definition	        Returns a value?
    Statement	Performs an action	     No
    Expression	Evaluates to a value	 Yes

    No semicolon on the last line → it's an expression → returns a value.
    Add a semicolon → it becomes a statement → returns nothing (()).

*/ 

fn main(){
    let x = 4;

    let y ={
        x + 1
    };

    println!("y: {y}");
    let z = add_number(3,2);
    println!("z: {z}");
}

fn add_number(x: i32, y: i32) -> i32{
    x + y
}