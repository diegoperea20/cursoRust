// ============================================================
//  rust_basics.rs
//  A comprehensive guide to Rust variables, types, and conditionals
// ============================================================

fn main() {
    // ──────────────────────────────────────────────────────
    // 1. VARIABLE DECLARATION
    // ──────────────────────────────────────────────────────

    // Immutable variable (default in Rust)
    let x = 10;
    println!("Immutable x = {}", x);

    // Mutable variable
    let mut y = 5;
    println!("Before mutation y = {}", y);
    y = 20;
    println!("After mutation  y = {}", y);

    // Constants — always immutable, type annotation required, SCREAMING_SNAKE_CASE
    const MAX_POINTS: u32 = 100_000;
    println!("Constant MAX_POINTS = {}", MAX_POINTS);

    // Shadowing — re-declare the same name (even with a different type)
    let z = 3;
    let z = z + 1;       // shadows the previous z
    let z = z * 2;
    println!("Shadowed z = {}", z); // 8

    // Shadowing allows type change (unlike mut)
    let spaces = "   ";           // &str
    let spaces = spaces.len();    // usize
    println!("spaces (now a number) = {}", spaces);


    // ──────────────────────────────────────────────────────
    // 2. SCALAR TYPES
    // ──────────────────────────────────────────────────────

    // --- Integer types ---
    // Signed integers: i8, i16, i32, i64, i128, isize
    // Unsigned integers: u8, u16, u32, u64, u128, usize
    let a_i8:   i8   = -128;
    let a_u8:   u8   = 255;
    let a_i32:  i32  = -2_147_483_648;
    let a_u32:  u32  = 4_294_967_295;
    let a_i64:  i64  = -9_223_372_036_854_775_808;
    let a_u64:  u64  = 18_446_744_073_709_551_615;
    let a_isize: isize = -100;   // platform size (32 or 64 bit)
    let a_usize: usize = 100;    // used for indexing

    println!("\n-- Integer types --");
    println!("i8   min: {}", a_i8);
    println!("u8   max: {}", a_u8);
    println!("i32  min: {}", a_i32);
    println!("u32  max: {}", a_u32);
    println!("i64  min: {}", a_i64);
    println!("u64  max: {}", a_u64);
    println!("isize: {} | usize: {}", a_isize, a_usize);

    // Integer literals
    let decimal     = 98_222;      // _ is a visual separator
    let hex         = 0xff;
    let octal       = 0o77;
    let binary      = 0b1111_0000;
    let byte        = b'A';        // u8 only
    println!("\nInteger literals  decimal={} hex={} octal={} binary={} byte={}",
             decimal, hex, octal, binary, byte);

    // --- Floating-point types ---
    let f32_val: f32 = 3.14_f32;
    let f64_val: f64 = 3.141_592_653_589_793;   // default for float literals
    println!("\n-- Float types --");
    println!("f32: {:.6}", f32_val);
    println!("f64: {:.15}", f64_val);

    // --- Boolean type ---
    let t: bool = true;
    let f: bool = false;
    println!("\n-- Boolean --");
    println!("true={} false={} AND={} OR={} NOT={}", t, f, t && f, t || f, !t);

    // --- Character type ---
    // char is a Unicode Scalar Value — 4 bytes, not just ASCII
    let letter: char      = 'Z';
    let emoji:  char      = '🦀';   // the Rust crab!
    let chinese: char     = '中';
    println!("\n-- Character --");
    println!("letter='{}' emoji='{}' chinese='{}'", letter, emoji, chinese);


    // ──────────────────────────────────────────────────────
    // 3. COMPOUND TYPES
    // ──────────────────────────────────────────────────────

    // --- Tuple ---
    // Fixed-length, can mix types
    let tup: (i32, f64, bool, char) = (500, 6.4, true, 'R');
    let (n, d, b, c) = tup;           // destructuring
    println!("\n-- Tuple --");
    println!("n={} d={} b={} c={}", n, d, b, c);
    println!("Direct access: tup.0={} tup.1={}", tup.0, tup.1);

    // Unit tuple () — the "empty" value / return type
    let unit: () = ();
    println!("unit tuple: {:?}", unit);

    // --- Array ---
    // Fixed-length, same type, stack-allocated
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let zeros = [0_i32; 8];          // [0, 0, 0, 0, 0, 0, 0, 0]
    println!("\n-- Array --");
    println!("arr[0]={} arr[4]={}", arr[0], arr[4]);
    println!("zeros length={}", zeros.len());


    // ──────────────────────────────────────────────────────
    // 4. STRING TYPES
    // ──────────────────────────────────────────────────────

    // &str — string slice, immutable reference, usually a literal
    let str_slice: &str = "Hello, Rust!";

    // String — heap-allocated, growable, owned
    let mut owned_string: String = String::from("Hello");
    owned_string.push_str(", world!");
    owned_string.push('!');

    // Convert between them
    let back_to_slice: &str = &owned_string;   // &String → &str (deref coercion)

    println!("\n-- Strings --");
    println!("&str:   {}", str_slice);
    println!("String: {}", owned_string);
    println!("slice of String: {}", back_to_slice);


    // ──────────────────────────────────────────────────────
    // 5. SPECIAL / STANDARD-LIBRARY TYPES
    // ──────────────────────────────────────────────────────

    // Vec<T> — heap-allocated growable array
    let mut vec: Vec<i32> = Vec::new();
    vec.push(10);
    vec.push(20);
    vec.push(30);
    println!("\n-- Vec --");
    println!("vec={:?} len={}", vec, vec.len());

    // Option<T> — either Some(value) or None (no null in Rust)
    let some_val: Option<i32> = Some(42);
    let no_val:   Option<i32> = None;
    println!("\n-- Option --");
    println!("some_val={:?} no_val={:?}", some_val, no_val);

    // Result<T, E> — either Ok(value) or Err(error)
    let ok_val:  Result<i32, &str> = Ok(200);
    let err_val: Result<i32, &str> = Err("Not Found");
    println!("\n-- Result --");
    println!("ok={:?} err={:?}", ok_val, err_val);


    // ──────────────────────────────────────────────────────
    // 6. TYPE INFERENCE & EXPLICIT ANNOTATIONS
    // ──────────────────────────────────────────────────────

    let inferred = 42;           // Rust infers i32
    let explicit: u64 = 42;     // forced to u64
    println!("\n-- Type inference --");
    println!("inferred (i32): {} | explicit (u64): {}", inferred, explicit);

    // Type casting with 'as'
    let big: f64  = 3.99;
    let small: i32 = big as i32;   // truncates decimal → 3
    println!("f64 {} cast to i32: {}", big, small);


    // ──────────────────────────────────────────────────────
    // 7. CONDITIONALS
    // ──────────────────────────────────────────────────────

    examples_conditionals();
}


fn examples_conditionals() {
    println!("\n\n╔══════════════════════════════════╗");
    println!("║       CONDITIONALS SECTION       ║");
    println!("╚══════════════════════════════════╝\n");

    let number = 7;

    // ─────────────────────────────────
    // A. if / else if / else
    // ─────────────────────────────────
    println!("── A. if / else if / else ──");
    if number < 0 {
        println!("{} is negative", number);
    } else if number == 0 {
        println!("number is zero");
    } else {
        println!("{} is positive", number);
    }

    // if as an expression (returns a value)
    let description = if number % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", number, description);


    // ─────────────────────────────────
    // B. loop (infinite loop + break with value)
    // ─────────────────────────────────
    println!("\n── B. loop ──");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 10;   // break returns a value from the loop
        }
    };
    println!("loop exited at counter={}, result={}", counter, result);

    // Labeled loops — break/continue outer loops
    println!("\n── B2. labeled loops ──");
    let mut found = (0, 0);
    'outer: for i in 0..5 {
        for j in 0..5 {
            if i + j == 6 {
                found = (i, j);
                break 'outer;   // breaks the outer loop
            }
        }
    }
    println!("First pair that sums to 6: {:?}", found);


    // ─────────────────────────────────
    // C. while
    // ─────────────────────────────────
    println!("\n── C. while ──");
    let mut n = 1;
    while n < 100 {
        n *= 2;
    }
    println!("First power of 2 >= 100: {}", n);


    // ─────────────────────────────────
    // D. for  (the idiomatic Rust loop)
    // ─────────────────────────────────
    println!("\n── D. for ──");

    // Range (exclusive end)
    print!("0..5 → ");
    for i in 0..5 {
        print!("{} ", i);
    }
    println!();

    // Range (inclusive end)
    print!("0..=5 → ");
    for i in 0..=5 {
        print!("{} ", i);
    }
    println!();

    // Iterating a collection
    let fruits = ["apple", "banana", "cherry"];
    for fruit in &fruits {
        print!("{} ", fruit);
    }
    println!();

    // With index via enumerate()
    for (i, fruit) in fruits.iter().enumerate() {
        println!("  fruits[{}] = {}", i, fruit);
    }

    // continue skips to the next iteration
    println!("\n── D2. continue ──");
    print!("Even numbers 0-9: ");
    for i in 0..10 {
        if i % 2 != 0 { continue; }
        print!("{} ", i);
    }
    println!();


    // ─────────────────────────────────
    // E. match (Rust's powerful switch)
    // ─────────────────────────────────
    println!("\n── E. match ──");
    let coin = 25_u32;
    let name = match coin {
        1  => "penny",
        5  => "nickel",
        10 => "dime",
        25 => "quarter",
        _  => "unknown",    // _ is the catch-all / wildcard
    };
    println!("Coin {} cents is a {}", coin, name);

    // match with ranges
    let score: u32 = 85;
    let grade = match score {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    };
    println!("Score {} → Grade {}", score, grade);

    // match with multiple patterns using |
    let day = 6_u8;
    let kind = match day {
        1 | 7 => "weekend",
        2..=6 => "weekday",
        _     => "invalid",
    };
    println!("Day {} is a {}", day, kind);

    // match on Option<T>
    println!("\n── E2. match on Option ──");
    let maybe: Option<i32> = Some(99);
    match maybe {
        Some(v) => println!("Got a value: {}", v),
        None    => println!("Nothing here"),
    }

    // match on Result<T, E>
    println!("\n── E3. match on Result ──");
    let res: Result<i32, &str> = Err("oops");
    match res {
        Ok(v)  => println!("Success: {}", v),
        Err(e) => println!("Error: {}", e),
    }

    // match with guards (extra conditions after =>)
    println!("\n── E4. match guard ──");
    let pair = (2, -2);
    match pair {
        (x, y) if x == y  => println!("equal"),
        (x, y) if x + y == 0 => println!("opposites! {} and {}", x, y),
        _                  => println!("other"),
    }

    // match with binding (@)
    println!("\n── E5. @ binding ──");
    let num = 15_u32;
    match num {
        n @ 1..=12  => println!("{} is a month number", n),
        n @ 13..=19 => println!("{} is a teen", n),
        n           => println!("{} is something else", n),
    }


    // ─────────────────────────────────
    // F. if let  (concise Option/Result matching)
    // ─────────────────────────────────
    println!("\n── F. if let ──");
    let config_max: Option<u8> = Some(3_u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to {}", max);
    } else {
        println!("No maximum configured");
    }


    // ─────────────────────────────────
    // G. while let  (loop while pattern matches)
    // ─────────────────────────────────
    println!("\n── G. while let ──");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("popped: {}  ", top);
    }
    println!();


    // ─────────────────────────────────
    // H. matches! macro  (quick boolean pattern check)
    // ─────────────────────────────────
    println!("\n── H. matches! macro ──");
    let ch = 'A';
    let is_uppercase = matches!(ch, 'A'..='Z');
    println!("'{}' is uppercase: {}", ch, is_uppercase);

    println!("\n✅ Done — all examples completed!");
}