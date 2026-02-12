use std::fs;

use std::io;

fn main() {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let a1 = fs::read_to_string(input.trim());
        println!("{}", a1.unwrap());
    }
    
}
