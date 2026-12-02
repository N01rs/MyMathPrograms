use std::io::{self, Write};

pub fn read_number(prompt: &str) -> f64 {
  print!("{}", prompt);
  io::stdout().flush().expect("Failed to flush");
  let mut input = String::new();
  io::stdin().read_line(&mut input).expect("Failed toread line");
  input.trim().parse().expect("Please enter a number")
}