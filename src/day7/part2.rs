use num_bigint::BigUint;
use num_traits::{One, Zero};

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
	let timelines = count_timelines(INPUT);
	println!("Day 7 - Part 2: Total timelines = {}", timelines);
}

fn count_timelines(input: &str) -> BigUint {
	let grid: Vec<Vec<char>> = input
		.lines()
		.map(|line| line.chars().collect())
		.collect();

	if grid.is_empty() {
		return BigUint::zero();
	}

	let height = grid.len();
	let width = grid[0].len();

	let (start_row, start_col) = find_start(&grid).expect("Start position S not found");

	let mut counts = vec![BigUint::zero(); width];
	counts[start_col] = BigUint::one();
	let mut total = BigUint::zero();

	for row_idx in start_row..height {
		let is_last_row = row_idx + 1 == height;
		let mut next = vec![BigUint::zero(); width];

		for col in 0..width {
			if counts[col].is_zero() {
				continue;
			}

			let val = counts[col].clone();
			match grid[row_idx][col] {
				'^' => {
					if is_last_row {
						if col > 0 {
							total += &val;
						}
						if col + 1 < width {
							total += &val;
						}
					} else {
						if col > 0 {
							next[col - 1] += &val;
						}
						if col + 1 < width {
							next[col + 1] += val;
						}
					}
				}
				_ => {
					if is_last_row {
						total += val;
					} else {
						next[col] += val;
					}
				}
			}
		}

		if is_last_row {
			break;
		}
		counts = next;
	}

	total
}

fn find_start(grid: &[Vec<char>]) -> Option<(usize, usize)> {
	for (row_idx, row) in grid.iter().enumerate() {
		if let Some(col_idx) = row.iter().position(|&ch| ch == 'S') {
			return Some((row_idx, col_idx));
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::count_timelines;
	use num_bigint::BigUint;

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
	fn test_example_timelines() {
		assert_eq!(count_timelines(EXAMPLE), BigUint::from(40u32));
	}
}