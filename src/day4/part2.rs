use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day4/input.dat")
        .expect("Failed to read input file");
    let total_removed = simulate_removals(&input);
    println!("Day 4 - Part 2: Total removed rolls = {}", total_removed);
}

fn simulate_removals(input: &str) -> usize {
    let mut grid: Vec<Vec<char>> = input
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

    let mut total_removed = 0;

    loop {
        let mut to_remove = Vec::new();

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
                    to_remove.push((y, x));
                }
            }
        }

        if to_remove.is_empty() {
            break;
        }

        for (y, x) in to_remove {
            if grid[y][x] == '@' {
                grid[y][x] = '.'; // remove the roll
                total_removed += 1;
            }
        }
    }

    total_removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part2() {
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

        assert_eq!(simulate_removals(input), 43);
    }
}