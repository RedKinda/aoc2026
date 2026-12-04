#![feature(portable_simd)]
pub mod b04;
pub use b04::{run, SAMPLE_OUTPUT};
pub const DAY: &str = "04";
pub const PART: &str = "b";
pub const INPUT: &str = include_str!("../input/04.txt");

pub fn main() {
    let sample_input = std::fs::read_to_string(format!("input/{}_sample.txt", DAY)).unwrap();
    let sample_result = run(sample_input.as_str());
    println!("Sample result day {}{}: {}", DAY, PART, sample_result);
    if sample_result != SAMPLE_OUTPUT {
        panic!(
            "Sample result {} does not match expected {}",
            sample_result, SAMPLE_OUTPUT
        );
    }

    let inp = std::fs::read_to_string(format!("input/{}.txt", DAY)).unwrap();
    let result = run(inp.as_str());
    println!("Result day {}{}: {}", DAY, PART, result);
    // for i in 0..1000000000 {
    //     run(inp.as_str());
    // }
}
