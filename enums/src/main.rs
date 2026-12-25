#[derive(Debug)]
struct IpV4Address(u8, u8, u8, u8);

#[derive(Debug)]
struct IpV6Address(String);

#[derive(Debug)]
enum IPAddressKind {
    V4(IpV4Address),
    V6(IpV6Address),
}

fn main() {
    let home = IPAddressKind::V4(IpV4Address(1, 2, 3, 4));
    route(home);

    let loopback = IPAddressKind::V6(IpV6Address(String::from("1.2.3.4.5.6")));
    route(loopback);
}

fn route(ip: IPAddressKind) {
    println!("Routing the request to IP {:?}", ip);
}
