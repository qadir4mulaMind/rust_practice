fn main() {
    route("1.2.3.4");
}

fn route(ip: &str) {
    println!("Routing the request to IP: {}", ip);
}
