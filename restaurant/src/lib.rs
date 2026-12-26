mod front_of_house {
    pub mod hosting {
        pub fn add_to_wishlist() {}
        fn seat_at_table() {}
    }

    mod service {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        sessional_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                sessional_fruit: String::from("peaches"),
            }
        }
    }
}

fn eat_at_restaurant() {
    let mut breakfast = back_of_house::Breakfast::summer("Wheat");
    breakfast.toast = String::from("rice");
    println!("I'd like {} toast please", breakfast.toast);
}
