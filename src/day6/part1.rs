const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let total = compute_grand_total(INPUT);
    println!("Day 6 - Part 1: Grand total = {}", total);
}

fn compute_grand_total(input: &str) -> u128 {
    let rows: Vec<&str> = input
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.trim().is_empty())
        .collect();

    assert!(rows.len() >= 2, "Input must contain number rows and an operator row");

    let max_len = rows.iter().map(|line| line.len()).max().unwrap_or(0);
    let grid: Vec<Vec<char>> = rows
        .iter()
        .map(|line| {
            let mut chars: Vec<char> = line.chars().collect();
            chars.resize(max_len, ' ');
            chars
        })
        .collect();

    let op_row_index = grid.len() - 1;
    let number_rows = op_row_index;

    let mut total: u128 = 0;
    let mut col = 0;
    while col < max_len {
        if column_is_empty(&grid, col) {
            col += 1;
            continue;
        }

        let start = col;
        while col < max_len && !column_is_empty(&grid, col) {
            col += 1;
        }
        let end = col;

        let numbers: Vec<u64> = (0..number_rows)
            .map(|row_idx| extract_number(&grid[row_idx][start..end]))
            .collect();

        let op_char = extract_operator(&grid[op_row_index][start..end]);

        let result = match op_char {
            '+' => numbers
                .iter()
                .map(|&value| value as u128)
                .sum::<u128>(),
            '*' => numbers
                .iter()
                .map(|&value| value as u128)
                .product::<u128>(),
            other => panic!("Unexpected operator: {}", other),
        };

        total += result;
    }

    total
}

fn column_is_empty(grid: &[Vec<char>], col: usize) -> bool {
    grid.iter().all(|row| row[col].is_whitespace())
}

fn extract_number(slice: &[char]) -> u64 {
    let text: String = slice.iter().collect();
    let trimmed = text.trim();
    assert!(
        !trimmed.is_empty(),
        "Encountered empty number field while parsing worksheet"
    );
    trimmed
        .parse::<u64>()
        .expect("Failed to parse number in worksheet")
}

fn extract_operator(slice: &[char]) -> char {
    slice
        .iter()
        .copied()
        .find(|c| !c.is_whitespace())
        .expect("Missing operator in worksheet")
}

#[cfg(test)]
mod tests {
    use super::compute_grand_total;

    const SAMPLE: &str = "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  \n";

    #[test]
    fn computes_sample_total() {
        assert_eq!(compute_grand_total(SAMPLE), 4_277_556);
    }
}