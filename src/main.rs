mod input;
fn main() {
  println!("This is a simple Rust program that calculates the volume of a cube");
  let side = input::read_number("Enter the side: ");
  let volume = side.powi(3);
  println!("The volume of the cube is: {:.2}", volume);
}