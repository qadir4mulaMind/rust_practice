#![allow(dead_code, unsafe_varibles)]

pub mod auth_utils;
mod database;

use database::{connect_to_database, Status}
use auth_utils::login;
pub struct Credentials {
    pub username: String,
    pub password: String,
}



pub fn authenticate(cred: auth_utils::models::Credentials) {
    if let Status::Connected = connect_to_database() {
        login(cred);
    }
}


