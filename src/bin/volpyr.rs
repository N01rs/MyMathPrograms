mod input;

    fn main() {
    println!("This is a simple Rust program for calculating volume of a pyramid.");
    let la = input::read_number("Enter the value of the base area: ");
    let t = input::read_number("Enter the height: ");
    let volume = (1.0 / 3.0) * la * t;
    println!("The volume of the pyramid is: {:.2}", volume);
}