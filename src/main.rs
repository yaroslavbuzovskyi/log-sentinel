use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("sample_logs/test_access.log").expect("The file could not be opened");
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line.unwrap();
        println!("Read: {}", line);
    }
}