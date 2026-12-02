use std::{collections::HashMap, fs::read_to_string};

const PATH: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn common() -> Vec<char> {
    let instructions: Vec<char> = read_to_string("./input/day2.txt")
        .unwrap()
        .chars()
        .collect();

    instructions
}

pub fn program_distance(instructions: Vec<char>) -> u32 {
    let mut current_position: usize = 0;
    let mut distance: u32 = 0;

    for instruction in instructions {
        // can't finish where it starts / repeated instruction means find the next one
        current_position += 1;
        distance += 1;

        while PATH[current_position % PATH.len()] != instruction {
            current_position += 1;
            distance += 1;
            /*
            println!(
                "Instruction: {}, current position: {}, distance: {}",
                instruction,
                PATH[current_position % PATH.len()],
                distance
            ); */
        }
    }

    distance
}

//pub fn distance_to_waypoint(target_waypoint: char, current_position: usize) {}

pub fn part1() {
    let instructions = common();

    let distance = program_distance(instructions);

    println!("Distance travelled: {}", distance)
}

pub fn part2() {
    let unordered_instructions = common();

    let mut instruction_count: HashMap<char, u16> = HashMap::new();

    for instruction in unordered_instructions {
        *instruction_count.entry(instruction).or_insert(0) += 1;
    }

    //println!("{:?}", instruction_count);

    // best arrangement is all the reds, then in descending order of the array.
    let mut instructions: Vec<char> = Vec::new();

    for _ in 0..instruction_count[&'r'] {
        instructions.push('r');
    }
    for i in (1..PATH.len()).rev() {
        let waypoint = PATH[i];

        if !instruction_count.contains_key(&waypoint) {
            continue;
        }

        for _ in 0..instruction_count[&waypoint] {
            instructions.push(waypoint);
        }
    }

    //println!("{:?}", instructions);

    let distance = program_distance(instructions);

    println!("Distance travelled: {}", distance)
}
