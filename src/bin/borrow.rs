/*

A reference is a Pointer borrow the value owned by someone else.
- Funciton only borrow no ownership transfer happens.
- References are immutable by default.
- Only ONE Mutable Reference at a Time.

    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;     // ❌ ERROR!

    println!("{r1}, {r2}");
- No Mixing Mutable + Immutable

    let mut s = String::from("hello");

    let r1 = &s;       // immutable — fine
    let r2 = &s;       // immutable — fine
    let r3 = &mut s;   // ERROR! can't have mutable while immutables exist

println!("{r1}, {r2}, and {r3}");


        main()                    calculate_length()
   ┌──────────────┐              ┌──────────────────┐
   │ s1           │              │ s                │
   │ ptr ─────────┼──► [hello]   │ ptr ─────────────┼──► (same heap!)
   │ len: 5       │              └──────────────────┘
   │ cap: 5       │                (s just points to s1's data)
   └──────────────┘
        OWNS the data              BORROWS it (no ownership)

- References are only "active" from where they're created to where they're last used. If they don't overlap, it's fine!
- A dangling reference points to memory that has already been freed. In C/C++, this causes crashes and security bugs.
- A reference is valid only inside the block.


*/

fn main(){

    // References.
    let s1 = String::from("Hello");
    let length_str = calculate_length(&s1); // pass the reference with '&'.
    println!("The Length of {s1} is {length_str}");

    // Mutable Reference
    let mut s2 = String::from("Bye");
    let mut_len = calculate_length_mut(&mut s2);
    print!("The Length of {s2} is {mut_len}");


    let mut s = String::from("Bhai Sabar kar.");
    let r1 = &s;      // immutable
    let r2 = &s;      // immutable
    println!("{r1} and {r2}");    // ← LAST use of r1, r2 here
    let r3 = &mut s;  // OK! r1, r2 are no longer used
    println!("{r3}");

}

fn calculate_length(s: &String) -> usize{
    s.len()
}

fn calculate_length_mut(s: &mut String) ->usize {
    s.push_str("Bye");
    s.len()
}