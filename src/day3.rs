use std::{fs::read_to_string, num::TryFromIntError, vec};

// true = tree, false = no tree
pub fn common() -> Vec<Vec<bool>> {
    let input_lines: Vec<String> = read_to_string("./input/day3.txt")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    let mut forest: Vec<Vec<bool>> = Vec::new();

    for i in 0..input_lines.len() {
        let line = &input_lines[i];
        let chars = line.chars();

        let mut row: Vec<bool> = Vec::new();

        for char in chars {
            if char == '#' {
                row.push(true);
            } else {
                row.push(false);
            }
        }

        forest.push(row);
    }

    forest
}

// test for a square given two corners on the same row. Returned corners are not ordered. y2 > y1.
fn test_for_square(
    forest: &Vec<Vec<bool>>,
    row1: usize,
    col1: usize,
    col2: usize,
) -> Option<[(usize, usize); 4]> {
    if col2 < col1 {
        panic!("col2 must be greater than col1");
    } else if col2 == col1 {
        panic!("col2 equals col1");
    }

    let mut corners: Vec<(usize, usize)> = vec![(row1, col1), (row1, col2)];

    let side_length = col2 - col1;
    let new_row = row1 + side_length;

    if new_row > forest.len() - 1 {
        return None;
    }

    // check if bottom left corner exists
    if forest[new_row][col1] == true {
        corners.push((new_row, col1));
    } else {
        return None;
    }

    // check if bottom right corner exists
    if forest[new_row][col2] == true {
        corners.push((new_row, col2));
    } else {
        return None;
    }

    Some(corners.try_into().unwrap())
}

// find the possible top right corners of rotated squares, given the top left corner,
// then execute tests (in another function) to see if they're actually rotated squares.
fn find_rotated_squares(
    forest: &Vec<Vec<bool>>,
    top_left: (usize, usize),
) -> Vec<[(usize, usize); 4]> {
    /*
      the 2nd point could be in the region between the point and the right/bottom of the forest
      excluding the column/row in which the point lies.
      . . . . . .
      . . X------
      . . | # # #
      . . | # # #
      hashtags are the search zone
    */

    let mut found_squares: Vec<[(usize, usize); 4]> = Vec::new();

    let search_row_range = (top_left.0 + 1, forest.len());
    let search_col_range = (top_left.1 + 1, forest[0].len());

    for row_idx in search_row_range.0..search_row_range.1 {
        for col_idx in search_col_range.0..search_col_range.1 {
            if forest[row_idx][col_idx] == true {
                match test_for_rotated_square(forest, top_left, (row_idx, col_idx)) {
                    Some(square) => found_squares.push(square),
                    None => {}
                };
            }
        }
    }

    found_squares
}

// test for a rotated square, given the top two corners
fn test_for_rotated_square(
    forest: &Vec<Vec<bool>>,
    top_left: (usize, usize),
    top_right: (usize, usize),
) -> Option<[(usize, usize); 4]> {
    /*
        1. work out translation vector for TL -> TR
        2. see if trees exist at the other two corners
    */

    let mut corners: Vec<(usize, usize)> = vec![top_left, top_right];

    let forest_bound = (forest.len() - 1, forest[0].len() - 1);

    let translation_tl_tr: (i32, i32) = (
        (top_right.0 - top_left.0).try_into().unwrap(),
        (top_right.1 - top_left.1).try_into().unwrap(),
    );

    // translation of top corner -> bottom corner
    let translation_t_b = (-translation_tl_tr.1, translation_tl_tr.0);

    // test bottom right corner
    let bottom_right = match translate_coord(top_right, translation_t_b, forest_bound) {
        Ok(coord) => coord,
        Err(_) => return None,
    };

    if forest[bottom_right.0][bottom_right.1] == true {
        corners.push(bottom_right);
    } else {
        return None;
    }

    // test bottom left corner
    let bottom_left = match translate_coord(top_left, translation_t_b, forest_bound) {
        Ok(coord) => coord,
        Err(_) => return None,
    };

    if forest[bottom_left.0][bottom_left.1] == true {
        corners.push(bottom_left);
    } else {
        return None;
    }

    //println!("{corners:?}");

    Some(corners.try_into().unwrap())
}

fn translate_coord(
    coordinate: (usize, usize),
    translation: (i32, i32),
    max_bound: (usize, usize),
) -> Result<(usize, usize), ()> {
    let coordinate_signed: (i32, i32) = (
        coordinate.0.try_into().unwrap(),
        coordinate.1.try_into().unwrap(),
    );

    let translated_coordinate_signed: (i32, i32) = (
        coordinate_signed.0 + translation.0,
        coordinate_signed.1 + translation.1,
    );

    let translated_coordinate: (usize, usize) = (
        match translated_coordinate_signed.0.try_into() {
            Ok(coord) => coord,
            Err(_) => return Err(()),
        },
        match translated_coordinate_signed.1.try_into() {
            Ok(coord) => coord,
            Err(_) => return Err(()),
        },
    );

    if translated_coordinate.0 > max_bound.0 || translated_coordinate.1 > max_bound.1 {
        return Err(());
    }

    Ok(translated_coordinate)
}

pub fn part1() -> u32 {
    let forest = common();

    let mut square_count: u32 = 0;

    for (row_idx, row) in forest.iter().enumerate() {
        let row_trees_iterator = row.iter().enumerate().filter(|(_, cell)| cell == &&true);

        // Iterate through trees in row
        for (tree_idx, (cell_idx, _)) in row_trees_iterator.clone().enumerate() {
            // see if there are any trees after it
            for (cell_idx2, _) in row_trees_iterator.clone().skip(tree_idx + 1) {
                // test for squares, if there is, add it.
                match test_for_square(&forest, row_idx, cell_idx, cell_idx2) {
                    Some(_) => square_count += 1,
                    None => {}
                }
            }
        }
    }

    println!("Squares: {}", square_count);

    square_count
}

pub fn part2() {
    let forest = common();

    let mut square_count: usize = 0;

    for (row_idx, row) in forest.iter().enumerate() {
        let row_trees_iterator = row.iter().enumerate().filter(|(_, cell)| cell == &&true);

        // Iterate through trees in row
        for (cell_idx, _) in row_trees_iterator {
            square_count += find_rotated_squares(&forest, (row_idx, cell_idx)).len();
        }
    }

    println!("Rotated Squares: {}", square_count);

    println!("Sum: {}", square_count + part1() as usize);
}
