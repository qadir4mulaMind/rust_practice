pub fn run() {
    let ordinals = [
        "first", "second", "third", "fourth", "fifth", "sixth",
        "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth",
    ];

    let gifts = [
        "a partridge in a pear tree", // Day 1 line (drop the rest in below)
        "day 2 gift",
        "day 3 gift",
        "day 4 gift",
        "day 5 gift",
        "day 6 gift",
        "day 7 gift",
        "day 8 gift",
        "day 9 gift",
        "day 10 gift",
        "day 11 gift",
        "day 12 gift",
    ];

    for day in 0..12 {
        println!(
            "On the {} day of Christmas, my true love sent to me",
            ordinals[day]
        );

        for gift in (0..=day).rev() {
            if gift == 0 && day != 0 {
                println!("and {}", gifts[gift]);
            } else {
                println!("{}", gifts[gift]);
            }
        }
        println!();
    }
}