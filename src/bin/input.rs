use std::io::{self, Write};
use std::f64::consts::PI;

pub fn read_number(prompt: &str) -> f64 {
  print!("{}", prompt);
  io::stdout().flush().expect("Failed to flush");
  let mut input = String::new();
  io::stdin().read_line(&mut input).expect("Failed to read line");
  input.trim().parse::<f64>().expect("Please enter a valid number")
}