fn main() {
    let _user1 = User{
        username: String::from("qadir321"),
        email: String::from("qadir@gmail.com"),
        signin_count: 6,
        active:false
    };

    let _user2 = User{
        email: String::from("another@gmail.com"),
        .._user1
    };

    println!("{}, {}", _user2.username, _user2.email);
    println!("{}", _user1.email);
}

struct User{
    active: bool, 
    username: String, 
    email: String,
    signin_count: u64,
}

fn build_user(username: String, email: String, signin_count: u64, active: bool) -> User{
     User{
        username,
        email,
        active,
        signin_count
     }
}