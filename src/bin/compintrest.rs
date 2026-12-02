mod input;

fn main() {
    println!("This is a simple Rust program that calculates the compound interest");
    let principal = input::read_number("Enter the principal amount: ");
    let rate: f64 = input::read_number("Enter the interest rate (as a percentage): ");
    let time: f64 = input::read_number("Enter the time (in years): ");
    let compoundings_per_year: f64 = input::read_number("Enter the number of times interest is compounded per year: ");
    let amount = principal * (1.0 + (rate / 100.0) / compoundings_per_year).powf(compoundings_per_year * time);
    println!("The amount after {} years is: {:.2}", time, amount);
}