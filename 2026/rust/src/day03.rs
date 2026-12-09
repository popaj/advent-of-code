/*
What now? Is this supposed to teach me a new word, `petrichor`? I would never have
learned it if I could have decided. Why did the Aussies come up with this word?

Looking at the input, it reminds me of a wrongly built inverted index from information
retrieval, where someone replaced the 1s and 0s with the wrong characters. Nevertheless,
let's build the inverted index of this input, where each line is a row (vector) of the matrix.

... then what?

I traverse the matrix row by row. I store the position of the first tree (#, or 1)
that I find. At the second tree I calculate the distance ∆ = x1 - x and check whether
the two trees are the top edge of a square. The top corners are (x/y) and (x1/y), so
both are in the same row. The square exists if there are trees at:
· (x/y+∆)
· (x1/y+∆)

Then the second tree becomes the new stored position.

Here I made a mistake in my thinking. This doesn't work for:

#..#..#

The first tree can also form a square with the third one, but my approach only ever
pairs neighbouring trees. So every tree has to be paired with every tree after it in
the row. The first tree has n-1 partners, the second n-2, and so on, and the last tree
has none. That is n(n-1)/2 pairs per row.

Since a square needs ∆ rows below its top edge, the last row can never hold a top edge,
and for every pair I still have to check that y+∆ is inside the grid.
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

/*
  Like in Part 1, I scan the grid line by line. Every tree A is a possible
  first corner. For every later cell B in the allowed region (same row to
  the right, or any row below and to the right), I skip it if it's ground.
  If it's a tree, I compute v = B − A = (dx, dy) and rotate it to
  w = (−dy, dx). The other two corners are B + w and A + w. If both are
  inside the grid and are trees, I count one square. Part 1 is the special
  case dy = 0.
 */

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

