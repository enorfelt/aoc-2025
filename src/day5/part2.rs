use std::fs;

use crate::day5::part1::{merge_ranges, parse_input};

pub fn solve() {
    let input = fs::read_to_string("src/day5/input.dat")
        .expect("Failed to read input file");

    let (ranges, _) = parse_input(&input);
    let merged = merge_ranges(ranges);
    let total_fresh = count_total_fresh_ids(&merged);

    println!(
        "Day 5 - Part 2: Total fresh ingredient IDs = {}",
        total_fresh
    );
}

fn count_total_fresh_ids(ranges: &[(i64, i64)]) -> i128 {
    ranges
        .iter()
        .map(|&(start, end)| (end as i128 - start as i128) + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day5::part1::{merge_ranges, parse_input};

    #[test]
    fn example_total_fresh_ids() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        let (ranges, _) = parse_input(input);
        let merged = merge_ranges(ranges);
        assert_eq!(count_total_fresh_ids(&merged), 14);
    }
}
