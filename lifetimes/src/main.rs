fn main() {
    let s1: String = String::from("Piyush"); // lifetime 'b
    let result: &str;

    {
        let s2: String = String::from("Piyush Garg"); // lifetime 'a
        result = longest(&s1, &s2);
    }

    println!("Longest String is {result}");
}

/**
 * Do string slices me se pehle string slice (`x`) ko return karta hai.
 *
 * # Lifetime
 * Return value ka lifetime `x` ke lifetime (`'a`) ke barabar hoga.
 * Isliye `s2` ke scope se bahar jaane par bhi `result` valid rehta hai.
 *
 * # Examples
 * ```
 * let s1 = String::from("Piyush");
 * let s2 = String::from("Piyush Garg");
 * let res = longest(&s1, &s2);
 * assert_eq!(res, "Piyush");
 * ```
 */
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    x
}
