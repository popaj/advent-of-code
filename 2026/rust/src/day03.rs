/*
  What now, is this supposed to teach me a new word, `petrichor`, which is indeed an idiotic word
  that i would have had not learned if i could have decided.
  Why did ausies came up with this word?

  Looking at the input, it reminds me at a wrong built inverted index from information retrieval.
  where someone replaced the the 1s and 0s with the wrong characters. 
  Nevertheless, let's build the inverted index of this input, where each line is a row of the matrix.

  ... then what?

  Now i start traversing the matrix row by row. I store the position of the first positive (1) that i find.
  At the encounter with the second `1` i calculate the ∆ of the x-values, and check whether it is a square:
  (x/y) (x1/y1) ∆ = x1 -x;
  Check if exists:
  · (x/y+∆)
  · (x1/y1+∆)

  for the second found `1`i would set theh position with its coordinates.

  But here i made a thought mistake. since, this case doesn't apply.
  #··#··#
  The first tree or `1` could also be square with the third x, so
  each line i have to iterate n-1, but the last of the trees that are in this

 */

use std::fs;
const FILENAME: &str = "../input/day03.txt";

fn main() -> std::io::Result<()> {

    let text = fs::read_to_string(FILENAME)?;

    let grid: Vec<Vec<bool>> = text
        .lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect();

    assert!(!grid.is_empty(), "input is empty");
    let width = grid[0].len();
    assert!(
        grid.iter().all(|row| row.len() == width),
        "rows have different lengths"
    );

    let total_squares = calculate_squares(&grid);
    println!("{width} x {} -> {total_squares} squares", grid.len());

    let total_rotated_squares = calculate_rotated_squares(&grid);
    println!("{width} x {} -> {total_rotated_squares} rotated quares", grid.len());

    Ok(())
}


fn calculate_squares(grid: &[Vec<bool>]) -> usize {
    let height = grid.len();
    let width = grid[0].len();
    let mut count = 0;

    for row in 0..height - 1 {
        for col in 0..width {
            let top_left_is_tree = grid[row][col];
            if !top_left_is_tree {
                continue;
            }

            for col2 in col + 1..width {
                let top_right_is_tree = grid[row][col2];
                if !top_right_is_tree {
                    continue;
                }

                let side = col2 - col;
                let bottom_row = row + side;

                let bottom_row_out_of_bounds = bottom_row >= height;
                if bottom_row_out_of_bounds {
                    break;
                }

                let bottom_left_is_tree = grid[bottom_row][col];
                let bottom_right_is_tree = grid[bottom_row][col2];
                let is_square = bottom_left_is_tree && bottom_right_is_tree;

                if is_square {
                    count += 1;
                }
            }
        }
    }

    count
}


fn calculate_rotated_squares(grid: &[Vec<bool>]) -> usize {
    let height = grid.len() as i32;
    let width = grid[0].len() as i32;
    let mut count = 0;

    let is_tree = |x: i32, y: i32| -> bool {
        let in_bounds = x >= 0 && x < width && y >= 0 && y < height;
        in_bounds && grid[y as usize][x as usize]
    };

    for y in 0..height {
        for x in 0..width {
            if !is_tree(x, y) {
                continue;
            }

            // side vector to the second corner, restricted to one quadrant
            for dx in 1..width {
                for dy in 0..height {
                    let (second_x, second_y) = (x + dx, y + dy);
                    if !is_tree(second_x, second_y) {
                        continue;
                    }

                    // rotate the side vector by 90 degrees
                    let (turn_x, turn_y) = (-dy, dx);

                    let third_is_tree = is_tree(second_x + turn_x, second_y + turn_y);
                    let fourth_is_tree = is_tree(x + turn_x, y + turn_y);

                    if third_is_tree && fourth_is_tree {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

