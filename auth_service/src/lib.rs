#![allow(dead_code, unsafe_varibles)]

pub mod auth_utils;
mod database;

use auth_utils::login;
use database::{Status, connect_to_database};
pub struct Credentials {
    pub username: String,
    pub password: String,
}

pub fn authenticate(cred: auth_utils::models::Credentials) {
    if let Status::Connected = connect_to_database() {
        login(cred);
    }
}
