const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let total = compute_grand_total_right_to_left(INPUT);
    println!("Day 6 - Part 2: Grand total = {}", total);
}

fn compute_grand_total_right_to_left(input: &str) -> u128 {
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
    let mut col: i32 = max_len as i32 - 1;

    while col >= 0 {
        if column_is_empty(&grid, col as usize) {
            col -= 1;
            continue;
        }

        let segment_end = col as usize;
        while col >= 0 && !column_is_empty(&grid, col as usize) {
            col -= 1;
        }
        let segment_start = (col + 1) as usize;

        let op_char = extract_operator(&grid[op_row_index][segment_start..=segment_end]);

        let mut numbers: Vec<u64> = Vec::new();
        let mut column = segment_end;
        loop {
            if column_has_digit(&grid, column, number_rows) {
                numbers.push(extract_column_number(&grid, column, number_rows));
            }

            if column == segment_start {
                break;
            }
            column -= 1;
        }

        assert!(
            !numbers.is_empty(),
            "No numbers found in worksheet segment columns {}..={}",
            segment_start,
            segment_end
        );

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

fn column_has_digit(grid: &[Vec<char>], col: usize, rows: usize) -> bool {
    (0..rows).any(|row| grid[row][col].is_ascii_digit())
}

fn extract_column_number(grid: &[Vec<char>], col: usize, rows: usize) -> u64 {
    let mut digits = String::new();
    for row in 0..rows {
        let ch = grid[row][col];
        if ch.is_ascii_digit() {
            digits.push(ch);
        }
    }

    assert!(
        !digits.is_empty(),
        "Column {} does not contain digits for a number",
        col
    );

    digits
        .parse::<u64>()
        .expect("Failed to parse vertical column into number")
}

fn extract_operator(slice: &[char]) -> char {
    slice
        .iter()
        .copied()
        .find(|c| !c.is_whitespace())
        .expect("Missing operator in worksheet segment")
}

#[cfg(test)]
mod tests {
    use super::compute_grand_total_right_to_left;

    const SAMPLE: &str = "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  \n";

    #[test]
    fn computes_sample_total_right_to_left() {
        assert_eq!(compute_grand_total_right_to_left(SAMPLE), 3_263_827);
    }
}
