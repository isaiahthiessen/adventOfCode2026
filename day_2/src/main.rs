use std::fs;

const COLOR_ORDER: &str = "roygbv";

fn load_puzzle_input (file_path: &str) -> String {
    let data = fs::read_to_string(file_path)
        .expect("Failed to read file {file_path}")
        .trim()
        .to_string();
    return data;
}

fn main() {
    let input = load_puzzle_input("input.txt");
    let mut distance: usize = 0;
    let color_order = COLOR_ORDER.to_string();
    let mut previous_position = 'r';

    for c in input.chars() {
        let delta: usize;
        let a = color_order.find(previous_position).unwrap();
        let b = color_order.find(c).unwrap();
        if b > a {
            delta = b - a;
        } else {
            delta = 6 - a + b;
        }
        distance += delta;
        println!("{previous_position} -> {c} = {delta}");
        previous_position = c;
    }

    println!("answer: {distance}");
}
