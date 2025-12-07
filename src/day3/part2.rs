use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day3/input.dat")
        .expect("Failed to read input file");
    
    let total = calculate_total_joltage(&input);
    println!("Day 3 - Part 2: Total output joltage is {}", total);
}

fn max_joltage_from_bank(bank: &str) -> u64 {
    let digits: Vec<char> = bank.chars().collect();
    let len = digits.len();
    
    if len < 12 {
        // Not enough batteries
        return 0;
    }
    
    if len == 12 {
        // Use all batteries
        return bank.parse::<u64>().unwrap_or(0);
    }
    
    // Greedy approach: select 12 digits to maximize the number
    // At each position, choose the largest digit that still allows us to select 12 digits total
    let mut result = String::new();
    let mut start = 0;
    
    for pos in 0..12 {
        // How many more digits do we need after this position?
        let remaining_needed = 12 - pos - 1;
        // What's the latest position we can choose from?
        let latest_pos = len - remaining_needed - 1;
        
        // Find the maximum digit in the range [start, latest_pos]
        let mut max_digit = '0';
        let mut max_idx = start;
        
        for i in start..=latest_pos {
            if digits[i] > max_digit {
                max_digit = digits[i];
                max_idx = i;
            }
        }
        
        result.push(max_digit);
        start = max_idx + 1;
    }
    
    result.parse::<u64>().unwrap_or(0)
}

fn calculate_total_joltage(input: &str) -> u64 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| max_joltage_from_bank(line.trim()))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_joltage_from_bank() {
        assert_eq!(max_joltage_from_bank("987654321111111"), 987654321111);
        assert_eq!(max_joltage_from_bank("811111111111119"), 811111111119);
        assert_eq!(max_joltage_from_bank("234234234234278"), 434234234278);
        assert_eq!(max_joltage_from_bank("818181911112111"), 888911112111);
    }

    #[test]
    fn test_example() {
        let input = "987654321111111
811111111111119
234234234234278
818181911112111";
        
        assert_eq!(calculate_total_joltage(input), 3121910778619);
    }
}

