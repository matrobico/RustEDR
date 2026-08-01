use std::io;
//use std::io::prelude::*;

fn main() {
    let mut input = String::new();
    let rustedr_version = 1.0;

    io::stdin().read_line(&mut input).expect("Failed to read line");
    let trimmed_input = input.trim();

    if trimmed_input == "version" {
        println!{"RustEDR Version: {}", rustedr_version};
    }
}