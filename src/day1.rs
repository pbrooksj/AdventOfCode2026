use std::{collections::HashMap, fs::read_to_string};

pub fn common() -> Vec<(u16, u16)> {
    let input_lines: Vec<String> = read_to_string("./input/day1.txt")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    let mut ids: HashMap<u16, u16> = HashMap::new();

    for input_line in input_lines.iter() {
        let id: u16 = input_line.parse().unwrap();

        *ids.entry(id).or_insert(0) += 1;
    }

    ids.into_iter().collect()
}

pub fn part1() {
    let mut id_vec = common();
    id_vec.sort_by(|a, b| b.1.cmp(&a.1));
    id_vec.truncate(3);

    let mut top_ids_multiplied: u32 = 1;

    for id in &id_vec {
        top_ids_multiplied *= u32::from(id.0);
    }

    println!("Top three: {:?}", id_vec);
    println!("ID Multiplied: {}", top_ids_multiplied)
}

pub fn part2() {
    let mut id_vec = common();
    id_vec.sort_by(|a, b| a.1.cmp(&b.1));
    id_vec.truncate(3);

    let mut bottom_ids_multiplied: u32 = 1;

    for id in &id_vec {
        bottom_ids_multiplied *= u32::from(id.0);
    }

    println!("Bottom three: {:?}", id_vec);
    println!("ID Multiplied: {}", bottom_ids_multiplied)
}
