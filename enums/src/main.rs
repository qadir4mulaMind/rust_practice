fn main() {
    let home = IPAddressKind::V4(String::from("1.2.3.4"));

    route(home);
}

fn route(ip: IPAddressKind) {
    println!("Routing the request to IP {:?}", ip);
}

#[derive(Debug)]
enum IPAddressKind {
    V4(String),
    V6(String),
}
