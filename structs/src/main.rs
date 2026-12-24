fn main() {
    let _user1 = User{
        email: String::from("qadir@gmail.com"),
        username: String::from("qadir0210"),
        active: true,
        signin_count: 0,
    };

    let mut _user2 = User{
        email: String::from("ali@gmail.com"),
        username: String::from("ali0210"),
        active: false,
        signin_count: 2,
    };

    println!("The name of user is: {}.", _user1.username);
    _user2.signin_count = 9;
    println!("The signin_count is: {}.", _user2.signin_count);
    let s1 = _user2.username;
    _user2.username = String::from("This is after move.");

    println!("string is {}", _user2.username);

    let _user3 = build_user(String::from("abdul321"), String::from("abdul@gmail.com"), 5, false);
}

struct User{
    active: bool, 
    username: String, 
    email: String,
    signin_count: u64,
}

fn build_user(username: String, email: String, signin_count: u64, active: bool) -> User{
     User{
        username: username,
        email:email,
        active:active,
        signin_count: signin_count
     }
}