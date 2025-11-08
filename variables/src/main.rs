const BITS_IN_A_BYTE: u8 = 8 * 1;
const TAB: &str = "    ";
const Z: u8 = 8;

fn main() {
    let mut x = 5;
    println!("The value of x is {x}");
    // error when x is not mut
    x = 6;
    println!("The value of x is {x}");

    // cannot mutate type of a variable

    /*

    let mut word = "word"; // &str, pointer to a string
    word = word.len(); // usize int type

    */

    /*
        Checking variables v0.1.0 (/Users/tanay/Library/Mobile Documents/com~apple~CloudDocs/Documents/rust/variables)
        error[E0308]: mismatched types
        --> src/main.rs:10:12
        |
        9 |     let mut word = "word"; // &str, pointer to a string
        |                    ------ expected due to this value
        10 |     word = word.len() // usize int type
        |            ^^^^^^^^^^ expected `&str`, found `usize`

        For more information about this error, try `rustc --explain E0308`.
        error: could not compile `variables` (bin "variables") due to 1 previous error
    */

    // shadowing variables
    let y = 10;
    println!("The value of y is {y}"); // should print 10
    let y = 5;
    println!("The value of y is {y}"); // should print 5, compiler looks at most recent value in the SCOPE
    let y = y * y; // 5 * 5 = 25
    println!("The value of y is {y}"); // should print 25

    // change scope
    {
        let y = y * 4; // 100
                       // should print 100 because the last seen value of y by the compiler is at line 31
                       // only changes within this block scope
        println!("The value of y is {y}");
    }
    // exit scope, y is now 25 again
    println!("The value of y is {y}"); // should print 25

    // usefulness example of shadowing
    let tabs = "    "; // an empty string equal to the tab spaces a user wants for text
    let tabs = tabs.len(); // shadowing allows for type to change, can use this value

    println!("The user wants a tab with {tabs} spaces");

    // constant expressions and variables
    println!("The number of bits in a byte is {BITS_IN_A_BYTE}!");

    println!(
        "{}This is the start of a paragraph and will be tabbed over 4 spaces.",
        TAB
    );
    println!(
        "{tab}This is the start of a line and uses a named argument in the format specifier",
        tab = TAB
    );
    println!(
        "{} {} This line has two positional arguments, both are the TAB const",
        TAB, TAB
    );
    let some_string = format!("{TAB}A formatted string with a TAB");
    println!("{some_string}");

    println!("The value of the const Z is {Z}");
}
