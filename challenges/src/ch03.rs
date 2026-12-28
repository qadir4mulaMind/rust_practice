pub fn run() {
    let mut x = 10;

    // 1. Safe mutable reference
    let r: &mut i32 = &mut x;
    *r = 20; // Safe, no unsafe block needed

    // 2. Raw pointer (C-style)
    let p: *mut i32 = &mut x as *mut i32; // Creating a raw pointer is safe!

    unsafe {
        *p = 30; // Dereferencing a raw pointer requires `unsafe`
        println!("x via raw pointer: {}", *p);
    }
}