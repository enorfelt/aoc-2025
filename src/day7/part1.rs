const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let splits = count_beam_splits(INPUT);
    println!("Day 7 - Part 1: Total beam splits = {}", splits);
}

fn count_beam_splits(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    if grid.is_empty() {
        return 0;
    }

    // Find the starting position S
    let mut start_col = 0;
    'outer: for row in &grid {
        for (col, &ch) in row.iter().enumerate() {
            if ch == 'S' {
                start_col = col;
                break 'outer;
            }
        }
    }

    use std::collections::HashSet;

    // Track active beam columns for the current row
    let mut current_beams: HashSet<usize> = HashSet::new();
    current_beams.insert(start_col);
    let mut split_count = 0;

    // Process beams row by row
    for row_idx in 0..grid.len() {
        let mut next_beams = HashSet::new();

        for &beam_col in &current_beams {
            // Check what's at this position
            if grid[row_idx][beam_col] == '^' {
                // Hit a splitter - count it and create two new beams
                split_count += 1;

                // Emit beam to the left
                if beam_col > 0 && row_idx + 1 < grid.len() {
                    next_beams.insert(beam_col - 1);
                }

                // Emit beam to the right
                if beam_col + 1 < grid[row_idx].len() && row_idx + 1 < grid.len() {
                    next_beams.insert(beam_col + 1);
                }
            } else {
                // Continue downward through empty space or S
                if row_idx + 1 < grid.len() {
                    next_beams.insert(beam_col);
                }
            }
        }

        current_beams = next_beams;
    }

    split_count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

    #[test]
    fn test_example() {
        assert_eq!(count_beam_splits(EXAMPLE), 21);
    }
}