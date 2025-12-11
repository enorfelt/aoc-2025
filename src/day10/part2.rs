const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let total = solve_all_machines(INPUT);
    println!("Day 10 - Part 2: Fewest button presses for joltage = {}", total);
}

fn solve_all_machines(input: &str) -> i64 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| solve_machine(line))
        .sum()
}

fn solve_machine(line: &str) -> i64 {
    let (buttons, targets) = parse_machine(line);
    min_button_presses_joltage(&buttons, &targets)
}

fn parse_machine(line: &str) -> (Vec<Vec<usize>>, Vec<i64>) {
    // Parse button schematics (x,y,z)
    let bracket_end = line.find(']').unwrap();
    let mut buttons = Vec::new();
    let rest = &line[bracket_end + 1..];
    
    let mut i = 0;
    let chars: Vec<char> = rest.chars().collect();
    while i < chars.len() {
        if chars[i] == '(' {
            let start = i + 1;
            while i < chars.len() && chars[i] != ')' {
                i += 1;
            }
            let content: String = chars[start..i].iter().collect();
            
            let mut button_indices = Vec::new();
            for num_str in content.split(',') {
                if let Ok(num) = num_str.trim().parse::<usize>() {
                    button_indices.push(num);
                }
            }
            buttons.push(button_indices);
        } else if chars[i] == '{' {
            break;
        }
        i += 1;
    }
    
    // Parse joltage requirements {a,b,c,...}
    let brace_start = line.find('{').unwrap();
    let brace_end = line.find('}').unwrap();
    let joltage_str = &line[brace_start + 1..brace_end];
    let targets: Vec<i64> = joltage_str
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    
    (buttons, targets)
}

/// Find minimum number of button presses to reach target joltage levels
/// This is: minimize sum(x_i) subject to A*x = b, x >= 0
fn min_button_presses_joltage(buttons: &[Vec<usize>], targets: &[i64]) -> i64 {
    let num_buttons = buttons.len();
    let num_counters = targets.len();
    
    if num_buttons == 0 {
        return if targets.iter().all(|&t| t == 0) { 0 } else { i64::MAX };
    }
    
    // Build matrix A where A[j][i] = 1 if button i affects counter j
    let mut matrix: Vec<Vec<i64>> = vec![vec![0; num_buttons]; num_counters];
    for (i, button) in buttons.iter().enumerate() {
        for &counter in button {
            if counter < num_counters {
                matrix[counter][i] = 1;
            }
        }
    }
    
    // Solve using extended Gaussian elimination
    solve_ilp(&matrix, targets)
}

#[derive(Clone, Copy, Debug)]
struct Rat { n: i64, d: i64 }

impl Rat {
    fn new(n: i64, d: i64) -> Self {
        if d == 0 { return Rat { n: 0, d: 0 }; }
        let g = gcd(n.abs(), d.abs()).max(1);
        let (n, d) = if d < 0 { (-n/g, -d/g) } else { (n/g, d/g) };
        Rat { n, d }
    }
    fn zero() -> Self { Rat { n: 0, d: 1 } }
    fn one() -> Self { Rat { n: 1, d: 1 } }
    fn is_zero(&self) -> bool { self.n == 0 && self.d != 0 }
    fn add(&self, other: &Rat) -> Rat {
        if self.d == 0 || other.d == 0 { return Rat { n: 0, d: 0 }; }
        Rat::new(self.n * other.d + other.n * self.d, self.d * other.d)
    }
    fn sub(&self, other: &Rat) -> Rat {
        self.add(&other.neg())
    }
    fn mul(&self, other: &Rat) -> Rat {
        if self.d == 0 || other.d == 0 { return Rat { n: 0, d: 0 }; }
        Rat::new(self.n * other.n, self.d * other.d)
    }
    fn div(&self, other: &Rat) -> Rat {
        if other.n == 0 { return Rat { n: 0, d: 0 }; }
        Rat::new(self.n * other.d, self.d * other.n)
    }
    fn mul_i64(&self, k: i64) -> Rat {
        Rat::new(self.n * k, self.d)
    }
    fn neg(&self) -> Rat { Rat { n: -self.n, d: self.d } }
    fn to_i64(&self) -> Option<i64> {
        if self.d == 0 || self.n % self.d != 0 { None }
        else { Some(self.n / self.d) }
    }
}

/// Solve the integer linear program: min sum(x) s.t. Ax = b, x >= 0
fn solve_ilp(matrix: &[Vec<i64>], targets: &[i64]) -> i64 {
    let num_rows = matrix.len();
    let num_cols = if matrix.is_empty() { 0 } else { matrix[0].len() };
    
    if num_cols == 0 {
        return if targets.iter().all(|&t| t == 0) { 0 } else { i64::MAX };
    }
    
    // Create augmented matrix [A | b]
    let mut aug: Vec<Vec<Rat>> = matrix
        .iter()
        .zip(targets.iter())
        .map(|(row, &t)| {
            let mut r: Vec<Rat> = row.iter().map(|&v| Rat::new(v, 1)).collect();
            r.push(Rat::new(t, 1));
            r
        })
        .collect();
    
    // Gaussian elimination to row echelon form
    let mut pivot_cols = Vec::new();
    let mut pivot_row = 0;
    
    for col in 0..num_cols {
        // Find non-zero entry
        let mut found = None;
        for row in pivot_row..num_rows {
            if !aug[row][col].is_zero() {
                found = Some(row);
                break;
            }
        }
        
        if let Some(swap_row) = found {
            aug.swap(pivot_row, swap_row);
            pivot_cols.push((pivot_row, col));
            
            let pivot_val = aug[pivot_row][col];
            
            // Divide pivot row by pivot value to make pivot = 1
            for c in 0..=num_cols {
                aug[pivot_row][c] = aug[pivot_row][c].div(&pivot_val);
            }
            
            // Eliminate this column from all other rows
            for row in 0..num_rows {
                if row != pivot_row && !aug[row][col].is_zero() {
                    let factor = aug[row][col];
                    for c in 0..=num_cols {
                        let sub = aug[pivot_row][c].mul(&factor);
                        aug[row][c] = aug[row][c].sub(&sub);
                    }
                }
            }
            
            pivot_row += 1;
        }
    }
    
    // Check consistency
    for row in pivot_row..num_rows {
        if !aug[row][num_cols].is_zero() {
            #[cfg(test)]
            eprintln!("Inconsistent system at row {}", row);
            return i64::MAX;
        }
    }
    
    // Build solution parametrized by free variables
    let pivot_col_set: Vec<usize> = pivot_cols.iter().map(|&(_, c)| c).collect();
    let free_cols: Vec<usize> = (0..num_cols)
        .filter(|c| !pivot_col_set.contains(c))
        .collect();
    
    let num_free = free_cols.len();
    

    
    let mut constants: Vec<Rat> = vec![Rat::zero(); num_cols];
    let mut coeffs: Vec<Vec<Rat>> = vec![vec![Rat::zero(); num_free]; num_cols];
    
    // Free variables: x_free = free_val (coefficient 1)
    for (j, &fc) in free_cols.iter().enumerate() {
        coeffs[fc][j] = Rat::one();
    }
    
    // Pivot variables from row echelon form
    // Each pivot row is: x_pivot + sum(a_fc * x_fc) = b
    // So: x_pivot = b - sum(a_fc * x_fc)
    for &(row, col) in pivot_cols.iter() {
        constants[col] = aug[row][num_cols];
        for (j, &fc) in free_cols.iter().enumerate() {
            coeffs[col][j] = aug[row][fc].neg();
        }
    }
    

    
    // Search for minimum sum solution with non-negative integers
    if num_free == 0 {
        let mut sum = 0i64;
        for i in 0..num_cols {
            match constants[i].to_i64() {
                Some(v) if v >= 0 => sum += v,
                _ => return i64::MAX,
            }
        }
        return sum;
    }
    
    let max_target = targets.iter().copied().max().unwrap_or(0);
    let max_search = (max_target * 2 + 100).min(1000) as i64;
    
    search_minimum(&constants, &coeffs, num_cols, num_free, max_search)
}

fn evaluate(constants: &[Rat], coeffs: &[Vec<Rat>], free_vals: &[i64]) -> Option<i64> {
    let mut sum = 0i64;
    for i in 0..constants.len() {
        let mut val = constants[i];
        for (j, &fv) in free_vals.iter().enumerate() {
            val = val.add(&coeffs[i][j].mul_i64(fv));
        }
        match val.to_i64() {
            Some(v) if v >= 0 => sum += v,
            _ => return None,
        }
    }
    Some(sum)
}

fn search_minimum(
    constants: &[Rat],
    coeffs: &[Vec<Rat>],
    _num_vars: usize,
    num_free: usize,
    max_search: i64,
) -> i64 {
    let mut min_sum = i64::MAX;
    let mut free_vals = vec![0i64; num_free];
    
    if num_free <= 3 {
        search_recursive(constants, coeffs, &mut free_vals, 0, max_search, &mut min_sum);
    } else {
        // For many free variables, use multiple starting points with local search
        for start in 0..=max_search.min(100) {
            free_vals.fill(start);
            if let Some(sum) = evaluate(constants, coeffs, &free_vals) {
                min_sum = min_sum.min(sum);
            }
            
            // Local search from this point
            loop {
                let current = evaluate(constants, coeffs, &free_vals);
                let current_sum = current.unwrap_or(i64::MAX);
                let mut improved = false;
                
                for i in 0..num_free {
                    for delta in [-1i64, 1, -10, 10] {
                        let new_val = (free_vals[i] + delta).max(0).min(max_search);
                        if new_val == free_vals[i] { continue; }
                        
                        let old = free_vals[i];
                        free_vals[i] = new_val;
                        
                        if let Some(new_sum) = evaluate(constants, coeffs, &free_vals) {
                            if new_sum < current_sum {
                                improved = true;
                                min_sum = min_sum.min(new_sum);
                                break;
                            }
                        }
                        free_vals[i] = old;
                    }
                    if improved { break; }
                }
                
                if !improved { break; }
            }
        }
    }
    
    min_sum
}

fn search_recursive(
    constants: &[Rat],
    coeffs: &[Vec<Rat>],
    free_vals: &mut Vec<i64>,
    depth: usize,
    max_search: i64,
    min_sum: &mut i64,
) {
    if depth == free_vals.len() {
        if let Some(sum) = evaluate(constants, coeffs, free_vals) {
            *min_sum = (*min_sum).min(sum);
        }
        return;
    }
    
    for v in 0..=max_search {
        free_vals[depth] = v;
        search_recursive(constants, coeffs, free_vals, depth + 1, max_search, min_sum);
        
        // Early termination
        if *min_sum < i64::MAX && v > *min_sum {
            break;
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine1() {
        let line = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        assert_eq!(solve_machine(line), 10);
    }

    #[test]
    fn test_machine2() {
        let line = "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}";
        assert_eq!(solve_machine(line), 12);
    }

    #[test]
    fn test_machine3() {
        let line = "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(solve_machine(line), 11);
    }

    #[test]
    fn test_example() {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(solve_all_machines(input), 33);
    }

}