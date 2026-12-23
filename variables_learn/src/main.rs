fn main() {
    let  t = ("qadir", 45, 3.5);
    let (x, y, z) = t;
    println!("{x}, {}, {}",y, z);

    println!("{}, {}, {}",t.0, t.1, t.2);
}