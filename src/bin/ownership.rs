/*
┌─────────────────────────────────────────────────────┐
│  1. Each value in Rust has an OWNER.                │
│  2. There can only be ONE owner at a time.          │
│  3. When the owner goes out of SCOPE,               │
│     the value is DROPPED (memory freed).            │
└─────────────────────────────────────────────────────┘


        STACK                          HEAP
   ┌──────────────┐
   │  s           │
   │  ┌────────┐  │ first address of heap memory....
   │  │ ptr    │──┼──────────►  ┌───┬───┬───┬───┬───┐
   │  ├────────┤  │             │ h │ e │ l │ l │ o │
   │  │ len: 5 │  │             └───┴───┴───┴───┴───┘
   │  ├────────┤  │
   │  │ cap: 5 │  │
   │  └────────┘  │
   └──────────────┘





           BEFORE                          AFTER  let s2 = s1;
   STACK              HEAP         STACK              HEAP
 ┌─────────┐                    ┌─────────┐
 │ s1      │                    │ s1      │  (grayed out — INVALID)
 │ ptr ────┼──► [hello]         │ ptr ────┼──┐
 │ len: 5  │                    │ len: 5  │  │
 │ cap: 5  │                    │ cap: 5  │  │
 └─────────┘                    └─────────┘  │
                                ┌─────────┐  │
                                │ s2      │  │
                                │ ptr ────┼──┘
                                │ len: 5  │
                                │ cap: 5  │
                                └─────────┘
                                (both pointed to same heap — now only s2 valid)


    gives_ownership()                    main()
   ┌────────────────┐                  ┌────────┐
   │ some_string    │─── return ─────► │ s1     │
   └────────────────┘                  └────────┘
   (moved out)                         (now owns it)


   main()                          takes_ownership()
   ┌────────┐                     ┌──────────────┐
   │ s      │─── move ──────────► │ some_string  │
   │ ptr ───┼──► [hello]          │ ptr ─────────┼──► [hello]
   └────────┘                     └──────────────┘
   s is INVALID after this call    dropped at function end

   main()                          makes_copy()
   ┌────────┐                     ┌──────────────┐
   │ x = 5  │─── copy ──────────► │ some_integer │
   └────────┘                     └──────────────┘
   x is STILL valid                copy dropped at end




Terminology: Copying pointer/len/cap without copying heap data is called a shallow copy. But because Rust also invalidates the source, it's called a move.

- When you overwrite a variable with a new value, the old value's memory is freed immediately.
- Want a real independent copy of the heap data? Use .clone():
- clone() can be expensive — it copies all heap data.
- Tuples of Copy types — e.g., (i32, i32) implement copy, but (i32, String) not implement copy 

*/

fn main() {

    let mut  s = String::from("Hello, ");

    // do stuff
    println!("{s}");

    s.push_str("world");

    println!("{s}"); 

    let x: i32 = 4;
    println!("{x}");
    // takes the copy of 'x' in 'y'
    let y: i32 = x;
    println!("{y}");

    let s1 = String::from("hello");
    let s2 = s1;              // NOT a copy — s1 is MOVED to s2. Using s1 after the move fails
    println!("{s2}");
    //println!("{s2}");  will result in error.

    let mut s3 = String::from("hello");
    s3 = String::from("ahoy");     // "hello" is dropped NOW
    println!("{s3}, world!");      // ahoy, world!

    let s4 = String::from("Peter");
    println!("{s4}");
    let s5 = s4.clone();
    println!("{s5}");

    takes_ownership(s);
    makes_copy(x);
    let sat = gives_ownership();
    println!("{sat}");
} // Scope ends rust automatically calls the drop(s) to free up the space. 



fn takes_ownership(some_string: String) {
    println!("{some_string}");
}   // some_string dropped here → heap freed

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}   // nothing special


fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string                          // moved out to caller
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string                             // moved in, then moved out
}