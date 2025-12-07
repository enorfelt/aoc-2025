use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day4/input.dat")
        .expect("Failed to read input file");
    let count = count_accessible_rolls(&input);
    println!("Day 4 - Part 1: Accessible rolls = {}", count);
}

fn count_accessible_rolls(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().collect())
        .collect();

    if grid.is_empty() {
        return 0;
    }

    let h = grid.len();
    let w = grid[0].len();

    let directions = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),          (0, 1),
        (1, -1),  (1, 0), (1, 1),
    ];

    let mut count = 0;

    for y in 0..h {
        for x in 0..w {
            if grid[y][x] != '@' {
                continue;
            }

            let mut neighbors = 0;
            for (dy, dx) in &directions {
                let ny = y as isize + dy;
                let nx = x as isize + dx;

                if ny < 0 || nx < 0 {
                    continue;
                }
                let ny = ny as usize;
                let nx = nx as usize;

                if ny >= h || nx >= w {
                    continue;
                }

                if grid[ny][nx] == '@' {
                    neighbors += 1;
                }
            }

            if neighbors < 4 {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_grid() {
        let input = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

        assert_eq!(count_accessible_rolls(input), 13);
    }
}