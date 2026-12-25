#[derive(Debug)]
enum IPAddressKind {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    let home = IPAddressKind::V4(2, 3, 4, 5);
    route(home);

    let loopback = IPAddressKind::V6(String::from("1.2.3.4.5.6"));
    route(loopback);
}

fn route(ip: IPAddressKind) {
    println!("Routing the request to IP {:?}", ip);
}
