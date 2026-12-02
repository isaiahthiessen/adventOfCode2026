use std::{collections::HashMap, fs};

fn load_puzzle_input (file_path: &str) -> String {
    let data = fs::read_to_string(file_path)
        .expect("Failed to read file {file_path}")
        .trim()
        .to_string();
    return data;
}

fn parse_puzzle_input(data: String) -> Vec<u32> {
    let mut items: Vec<u32> = Vec::new();
    for s in data.split("\n") {
        let val: u32 = s.parse().unwrap();
        items.push(val);
    }
    return items;
}

fn main() {
    let file_data = load_puzzle_input("input.txt");
    let input = parse_puzzle_input(file_data);

    let mut counts: HashMap<u32, u32>  = HashMap::new();

    for v in input {
        let c = counts.entry(v).or_insert(1);
        *c += 1;
    }

    let mut count_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    let l = count_vec.len();
    let part_1_answer: u32 = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
    let part_2_answer: u32 = count_vec[l - 1].0 * count_vec[l - 2].0 * count_vec[l - 3].0;

    println!("part_1_answer: {part_1_answer}");
    println!("part_2_answer: {part_2_answer}");
}


