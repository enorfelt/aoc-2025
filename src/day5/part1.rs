use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day5/input.dat")
        .expect("Failed to read input file");

    let (ranges, ids) = parse_input(&input);
    let merged = merge_ranges(ranges);
    let fresh_count = count_fresh(&merged, &ids);

    println!("Day 5 - Part 1: Fresh ingredient IDs = {}", fresh_count);
}

pub(crate) fn parse_input(input: &str) -> (Vec<(i64, i64)>, Vec<i64>) {
    let (ranges_block, ids_block) = input
        .split_once("\n\n")
        .expect("Input must contain a blank line between ranges and IDs");

    let ranges = ranges_block
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (start, end) = line
                .split_once('-')
                .expect("Range line should contain '-'");
            let start: i64 = start.trim().parse().expect("Invalid range start");
            let end: i64 = end.trim().parse().expect("Invalid range end");
            if start <= end {
                (start, end)
            } else {
                (end, start)
            }
        })
        .collect();

    let ids = ids_block
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().parse::<i64>().expect("Invalid ingredient ID"))
        .collect();

    (ranges, ids)
}

pub(crate) fn merge_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if ranges.is_empty() {
        return ranges;
    }

    ranges.sort_by_key(|&(start, _)| start);
    let mut merged = Vec::with_capacity(ranges.len());
    let mut current = ranges[0];

    for &(start, end) in &ranges[1..] {
        if start <= current.1 + 0 {
            current.1 = current.1.max(end);
        } else {
            merged.push(current);
            current = (start, end);
        }
    }
    merged.push(current);

    merged
}

fn count_fresh(ranges: &[(i64, i64)], ids: &[i64]) -> usize {
    ids.iter()
        .filter(|&&id| ranges.iter().any(|&(start, end)| id >= start && id <= end))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        let (ranges, ids) = parse_input(input);
        let merged = merge_ranges(ranges);
        assert_eq!(count_fresh(&merged, &ids), 3);
    }
}
