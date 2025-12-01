use std::fs::File;
use std::io::{BufRead, BufReader};

pub(crate) fn stream_inputs(filename: &str) -> impl Iterator<Item = String> {
    let file = File::open(filename).expect("Could not open file");
    let reader = BufReader::new(file);

    reader.lines().map(|line| line.unwrap())
}


pub(crate) fn rotation_to_step(rotation: &str) -> i32 {
    let number: i32 = rotation[1..].parse::<i32>().unwrap();
    match rotation {
        r if r.starts_with("R") => number,
        r if r.starts_with("L") => -number,
        _ => panic!("Invalid rotation"),
    }
}
