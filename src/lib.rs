use std::fs;
mod day1;
use day1 as day;
mod reuse;

pub fn real_main() -> u128 {
    let file: &str = "src/input-main.txt";
    let contents = fs::read_to_string(file).expect("File not found");
    let output = day::main(&contents);
    output
}
