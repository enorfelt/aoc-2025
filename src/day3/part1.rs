use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day3/input.dat")
        .expect("Failed to read input file");
    
    let total = calculate_total_joltage(&input);
    println!("Day 3 - Part 1: Total output joltage is {}", total);
}

fn max_joltage_from_bank(bank: &str) -> u32 {
    let digits: Vec<char> = bank.chars().collect();
    
    if digits.len() < 2 {
        return 0;
    }
    
    let mut max_joltage = 0;
    
    // Try all pairs of batteries (i, j) where i < j
    for i in 0..digits.len() {
        for j in (i+1)..digits.len() {
            if let (Some(d1), Some(d2)) = (digits[i].to_digit(10), digits[j].to_digit(10)) {
                let joltage = d1 * 10 + d2;
                max_joltage = max_joltage.max(joltage);
            }
        }
    }
    
    max_joltage
}

fn calculate_total_joltage(input: &str) -> u32 {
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
        assert_eq!(max_joltage_from_bank("987654321111111"), 98);
        assert_eq!(max_joltage_from_bank("811111111111119"), 89);
        assert_eq!(max_joltage_from_bank("234234234234278"), 78);
        assert_eq!(max_joltage_from_bank("818181911112111"), 92);
    }

    #[test]
    fn test_example() {
        let input = "987654321111111
811111111111119
234234234234278
818181911112111";
        
        assert_eq!(calculate_total_joltage(input), 357);
    }
    
    #[test]
    fn test_individual_cases() {
        // Simple case: 12345, best is 45
        assert_eq!(max_joltage_from_bank("12345"), 45);
        
        // All same: 11111, best is 11
        assert_eq!(max_joltage_from_bank("11111"), 11);
        
        // Large numbers at different positions
        assert_eq!(max_joltage_from_bank("19"), 19);
        assert_eq!(max_joltage_from_bank("91"), 91);
    }
}
