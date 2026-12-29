use std::io; // standard input output library

const MAX_WEIGHT: u32 = 30_000; // must alwasy have type written and here 30_000 = 30000. it's for readibality

/*
 * fn starts a function then name
 * inside parentheses we write parameters, every parameter must have it's type defined
 * then we write -> and then return type
 * a function gives back the value of the last expression in it's body
 * we use return when we want to leave early before the end
 */
fn price_for(weight: u32) -> u32 {
    if weight == 0 {
        return 0;
    }
    match weight {
        0..=2000 => 450,
        _ => 820,
    }
}

// Note : semicolon turns expression into statement
// statements do something but does not gives value whicle expression gives value
// in error () means unit means no value

/*
 * In rust, function always takes fix number of arguments each with fix type
 * println! can have many arguments and it also has to match that {} and value match up
 * so it's macro
 */

// we can write our own macro like below
macro_rules! label {
    ($($line:expr),*) => {
        $(println!("| {}",$line);)*
    };
}

fn main() {
    let mut weight = 1200; // rust automatically assign type, here default integer type is i32
    weight = 1350;
    // by default all variables are immutable
    // to make if mutable we require to add `mut`
    // we can also use shadowing to change value
    let weight = weight + 50;
    // shadowing can change type too
    let weight = "1250";
    let weight: u32 = weight.parse().unwrap();
    let fragile: bool = true; // boolean can be true or false
    let letter: char = 'A';

    // tuple
    let parcel: (i32, bool) = (1250, true);
    let w = parcel.0;
    let f = parcel.1;
    let (weight, fragile) = parcel;

    // array : one type and fixed size only
    let shelf: [u32; 3] = [1250, 800, 2100];
    let first = shelf[0];
    let last = shelf[2];
    // if we write let x = shelf[3]; compiler will spot it and will refuse to build
    /*
     * let shelf:[u32;3] = [1250,800,2100];
     * let slot = scan_slot();
     * let x = shelf[slot];
     * in this case if slot comes >=3 then in this case compiler can not find it
     * at runtime program panics and stops. it shows error as index out of bound.
     */

    /*
     * u - unsigned
     * i - signed
     * defult - i32
     * usize - matched computer architecture
     *
     * f - floating
     * default - f64
     */

    let a: f64 = 0.1;
    let b: f64 = 0.2;
    println!("{}", a + b);
    // we get value 0.30000000000000004
    // so to store money let say $4.50 we use 450 cents to store it. and convert back when printing.

    /*
     * In case of overflow,
     * in dev build, program panickes with message of attempt to add with overflow
     * in release build, number wraps around. let say for u8, 256 becomes 0.
     */
    let count: u8 = 255;
    let a = count.checked_add(1);
    // either ans or None if not possible - here None
    let b = count.saturating_add(1);
    // stops at the end - here 255
    let c = count.wrapping_add(1);
    // wraps around on purpose - here 0
    println!("{a:?} {b} {c}");

    // Rust never mixes number type by self it will give compile error
    // we convert it using as
    let a: u32 = 1250;
    let b: u64 = 5000;
    let sum = b + a as u64;
    println!("{sum}");

    let big: u16 = 300;
    let small = u8::try_from(big);
    println!("{small:?}");

    let price: u32 = 450;
    let dollar = price / 100;
    let cents = price % 100;
    println!("${dollar}.{cents:02}");
    // plain {} prints the value in form ment for users
    // tuple of array can not be print using {array_name} or {tuple}
    // for that we add colon and question mark like {array_name:?}
    // here :? is debug formate ment for developers

    // decision making
    // 2 type - if and match
    // condition must be bool, rust do not consider number as true or false like c,c++
    // so `if weight` will give compile error we need `if weight > 0`
    let weight: u32 = 23500;
    let mut label = String::from("CXB-1310");
    if weight > 20000 {
        label.push_str("HEAVY");
    }
    println!("{}", label);
    // in rust if is an expression which produces value
    // note that there is no semicolon after value inside condition block like only `"HEAVY"` not `"HEAVY";`
    // all blocks must return same type of value
    let handling = if weight > 20000 { "HEAVY" } else { "STANDARD" };
    println!("{}", handling);

    let weight: u32 = 2400;
    let cents = if weight < 1000 {
        450
    } else if weight < 5000 {
        790
    } else if weight < 20000 {
        1490
    } else {
        2900
    };
    println!("{} cents", cents);

    /*
     * match compares value against a list of patterns from top to bottom and run the first one that fits
     * each pattern with the code after it is called arm
     * match must cover every possible value
     */
    // here ..= means both end value is included
    // _ matches anything thats left
    let cents = match weight {
        0..=999 => 450,
        1000..=4999 => 790,
        5000..=19999 => 1490,
        _ => 2900,
    };
    println!("{} cents", cents);

    // repeating things
    // loop - repeates forever until we break
    // loop can also hand back value through break
    let shelf = ["CXB-1024", "CXB-2210", "", "CXB-0977"];
    let mut slot = 0;
    let free = loop {
        if shelf[slot].is_empty() {
            break slot;
        }
        slot += 1;
    };
    println!("Free slot: {}", free);
    // while loop - it repeats until the condition is true
    let mut room_kg = 9;
    let parcel_kg = 3;
    while room_kg >= parcel_kg {
        room_kg -= parcel_kg;
        println!("Loaded, {} kg left", room_kg);
    }
    // for - goes through values one at a time
    for van in 1..=3 {
        println!("Van {} ready", van);
    }
    // 0..=3 -> 0,1,2,3
    // 0..3 -> 0,1,2

    // also loop over array using for
    for code in shelf {
        println!("{}", code);
    }

    // when same code needed i more then one place we will five it a name (create function)
    let cents = price_for(weight);

    let a = vec![5, 7, 9];
    // creates vector (array that can grow)
    let (dollars, rest) = (cents / 100, cents % 100);
    let text = format!("${dollars}.{rest:02}");
    // format! works like println! but gives value back instead of prinitng it

    label!("CXB-1024", "Emma Carter", "$4.50");

    // input-output
    println!("Weight in grams:");
    let mut weight = String::new();
    io::stdin()
        .read_line(&mut weight)
        .expect("Could not read input");
    let weight: u32 = weight.trim().parse().expect("Please type a number");
    println!("{}", weight);

    // batter way
    let weight: u32 = loop {
        println!("Weight in grams:");
        let mut text = String::new();
        io::stdin()
            .read_line(&mut text)
            .expect("Could not read input");
        match text.trim().parse() {
            Ok(n) => break n,
            Err(_) => println!("Whole grams only"),
        }
    };
    println!("{}", weight);
}
