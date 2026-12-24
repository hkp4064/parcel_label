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
}
