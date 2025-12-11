const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let total = solve_all_machines(INPUT);
    println!("Day 10 - Part 1: Fewest button presses = {}", total);
}

fn solve_all_machines(input: &str) -> usize {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| solve_machine(line))
        .sum()
}

fn solve_machine(line: &str) -> usize {
    let (target, buttons) = parse_machine(line);
    min_button_presses(target, &buttons)
}

fn parse_machine(line: &str) -> (u64, Vec<u64>) {
    // Parse [.##.] pattern
    let bracket_start = line.find('[').unwrap();
    let bracket_end = line.find(']').unwrap();
    let pattern = &line[bracket_start + 1..bracket_end];
    
    let mut target: u64 = 0;
    for (i, c) in pattern.chars().enumerate() {
        if c == '#' {
            target |= 1 << i;
        }
    }
    
    // Parse button schematics (x,y,z)
    let mut buttons = Vec::new();
    let rest = &line[bracket_end + 1..];
    
    let mut i = 0;
    let chars: Vec<char> = rest.chars().collect();
    while i < chars.len() {
        if chars[i] == '(' {
            // Find matching )
            let start = i + 1;
            while i < chars.len() && chars[i] != ')' {
                i += 1;
            }
            let content: String = chars[start..i].iter().collect();
            
            let mut button: u64 = 0;
            for num_str in content.split(',') {
                if let Ok(num) = num_str.trim().parse::<usize>() {
                    button |= 1 << num;
                }
            }
            buttons.push(button);
        } else if chars[i] == '{' {
            // Stop at joltage requirements
            break;
        }
        i += 1;
    }
    
    (target, buttons)
}

/// Find minimum number of button presses to reach target state
/// Uses Gaussian elimination over GF(2) to find all solutions, then picks minimum weight
fn min_button_presses(target: u64, buttons: &[u64]) -> usize {
    let n = buttons.len();
    
    if n == 0 {
        return if target == 0 { 0 } else { usize::MAX };
    }
    
    // Build augmented matrix: each row is [button_bits | 1_at_button_index]
    // We'll use the augmented part to track which buttons are used
    let mut matrix: Vec<(u64, u64)> = buttons
        .iter()
        .enumerate()
        .map(|(i, &b)| (b, 1u64 << i))
        .collect();
    
    // Gaussian elimination over GF(2)
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();
    
    for col in 0..64 {
        // Find a row with 1 in this column
        let mut found = None;
        for row in pivot_row..n {
            if (matrix[row].0 >> col) & 1 == 1 {
                found = Some(row);
                break;
            }
        }
        
        if let Some(swap_row) = found {
            matrix.swap(pivot_row, swap_row);
            pivot_cols.push((pivot_row, col));
            
            // Eliminate this column from other rows
            for row in 0..n {
                if row != pivot_row && (matrix[row].0 >> col) & 1 == 1 {
                    matrix[row].0 ^= matrix[pivot_row].0;
                    matrix[row].1 ^= matrix[pivot_row].1;
                }
            }
            
            pivot_row += 1;
        }
    }
    
    // Now find a particular solution for target
    let mut solution: u64 = 0;
    let mut remaining_target = target;
    
    // Back-substitute using pivot columns
    for &(row, col) in pivot_cols.iter().rev() {
        if (remaining_target >> col) & 1 == 1 {
            solution ^= matrix[row].1;
            remaining_target ^= matrix[row].0;
        }
    }
    
    // Check if solution exists
    if remaining_target != 0 {
        return usize::MAX; // No solution
    }
    
    // Find free variables (buttons not in pivot positions)
    let pivot_rows: Vec<usize> = pivot_cols.iter().map(|&(r, _)| r).collect();
    let free_vars: Vec<usize> = (0..n)
        .filter(|i| !pivot_rows.contains(i))
        .collect();
    
    // The null space is spanned by the rows not used as pivots
    // For each free variable, we can toggle it and adjust the solution
    let null_space: Vec<u64> = free_vars
        .iter()
        .map(|&row| matrix[row].1)
        .collect();
    
    // Search through all combinations of null space vectors to find minimum weight solution
    let num_free = null_space.len();
    let mut min_presses = solution.count_ones() as usize;
    
    // If too many free variables, use heuristic search instead of exhaustive
    if num_free <= 20 {
        for mask in 0u64..(1 << num_free) {
            let mut candidate = solution;
            for (i, &null_vec) in null_space.iter().enumerate() {
                if (mask >> i) & 1 == 1 {
                    candidate ^= null_vec;
                }
            }
            min_presses = min_presses.min(candidate.count_ones() as usize);
        }
    }
    
    min_presses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine1() {
        let line = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        assert_eq!(solve_machine(line), 2);
    }

    #[test]
    fn test_machine2() {
        let line = "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}";
        assert_eq!(solve_machine(line), 3);
    }

    #[test]
    fn test_machine3() {
        let line = "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(solve_machine(line), 2);
    }

    #[test]
    fn test_example() {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(solve_all_machines(input), 7);
    }
}