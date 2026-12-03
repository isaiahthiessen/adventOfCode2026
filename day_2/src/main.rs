use std::fs;

const COLOR_ORDER: &str = "roygbv";
const MAX_HOP: usize = 6;

fn load_puzzle_input (file_path: &str) -> String {
    let data = fs::read_to_string(file_path)
        .expect("Failed to read file {file_path}")
        .trim()
        .to_string();
    return data;
}

// part 1
fn calc_distance(program: &str) -> usize {
    let mut distance: usize = 0;
    let color_order = COLOR_ORDER.to_string();
    let mut previous_position = 'r';

    for c in program.chars() {
        let delta: usize;
        let a = color_order.find(previous_position).unwrap();
        let b = color_order.find(c).unwrap();
        if b > a {
            delta = b - a;
        } else {
            delta = MAX_HOP - a + b;
        }
        distance += delta;
        println!("{previous_position} -> {c} = {delta}");
        previous_position = c;
    }
    return distance;
}

// part 2
fn optimize_distance(program: &str) -> String {
    let color_order = COLOR_ORDER.to_string();
    let mut curr_position = 'r';
    let mut curr_index = color_order.find(curr_position);
    let mut new_program = String::new();

    // farthest hop is to the same color, then the one before it, etc.
    for c in program.chars() {
        println!("{c}");
    }

    println!("{new_program}");
    return new_program;
}

fn main() {
    let input = load_puzzle_input("test.txt");
    let distance = calc_distance(&input);

    let optimized_program = optimize_distance(&input);
    let optimized_distance= calc_distance(&optimized_program);

    println!("part 1 answer: {distance}");
    println!("part 2 answer: {optimized_distance}")
}
