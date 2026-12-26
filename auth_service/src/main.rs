use auth_service::{Credentials, authenticate};
fn main() {
    let cred = Credentials{
        username: String::from("qadirdevops"),
        password: String::from("admin123"),
    };

    authenticate(cred);
}
