const MAX_WEIGHT: u32 = 30_000; // must alwasy have type written and here 30_000 = 30000. it's for readibality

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
}
