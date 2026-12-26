#![allow(dead_code, unsafe_varibles)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

mod DataBase {
    pub enum Status {
        Connected,
        Intrupted,
    }

    pub fn connect_to_database() -> Status {
        // connect to db
        Status::Connected
    }

    pub fn get_user() {
        // Featch the user from db and return
    }
}

pub mod auth_utils {

    pub fn login(cred: models::Credentials) {
        // try to login the user
        crate::DataBase::get_user()
    }

    pub mod models {
        pub struct Credentials {
            pub username: String,
            pub password: String,
        }
    }
}

pub fn authenticate(cred: auth_utils::models::Credentials) {
    if let DataBase::Status::Connected = DataBase::connect_to_database() {
        auth_utils::login(cred);
    }
}

pub mod util;
