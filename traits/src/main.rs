trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("Captain speaking.");
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up!");
    }
}

fn main() {
    let person = Human;
    // person.fly(); // Error: multiple applicable items in scope

    Pilot::fly(&person); // Output: Captain speaking.
    Wizard::fly(&person); // Output: Up!
}
