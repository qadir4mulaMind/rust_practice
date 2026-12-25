fn main() {
    let google_address = IpAddress {
        address: String::from("1.2.3.4"),
        kind: IPAddressKind::V4,
    };

    let backup_address = IpAddress {
        address: String::from("1.2.3.4"),
        kind: IPAddressKind::V6,
    };

    route(google_address);
    route(backup_address);
}

fn route(ip: IpAddress) {
    println!("Routing the request to IP {:?}", ip);
}

#[derive(Debug)]
enum IPAddressKind {
    V4,
    V6,
}

#[derive(Debug)]
struct IpAddress {
    address: String,
    kind: IPAddressKind,
}
