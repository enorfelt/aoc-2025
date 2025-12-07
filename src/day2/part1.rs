use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day2/input.dat")
        .expect("Failed to read input file");
    
    let sum = sum_invalid_ids(&input);
    println!("Day 2 - Part 1: Sum of invalid IDs is {}", sum);
}

fn is_invalid_id(num: u64) -> bool {
    let s = num.to_string();
    let len = s.len();
    
    // Must be even length to be repeatable
    if len % 2 != 0 {
        return false;
    }
    
    // Check if first half equals second half
    let mid = len / 2;
    let first_half = &s[..mid];
    let second_half = &s[mid..];
    
    // Also check that first half doesn't have leading zeros
    // (which would mean the original number had a "zero" in the middle)
    first_half == second_half && !first_half.starts_with('0')
}

fn sum_invalid_ids(input: &str) -> u64 {
    let mut total = 0u64;
    
    // Parse the input - ranges are separated by commas
    let ranges: Vec<&str> = input.trim().split(',').collect();
    
    for range in ranges {
        let range = range.trim();
        if range.is_empty() {
            continue;
        }
        
        // Parse start-end
        let parts: Vec<&str> = range.split('-').collect();
        if parts.len() != 2 {
            continue;
        }
        
        let start: u64 = parts[0].parse().expect("Failed to parse start");
        let end: u64 = parts[1].parse().expect("Failed to parse end");
        
        // Check each number in the range
        for num in start..=end {
            if is_invalid_id(num) {
                total += num;
            }
        }
    }
    
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_invalid_id() {
        assert!(is_invalid_id(55)); // 5 twice
        assert!(is_invalid_id(6464)); // 64 twice
        assert!(is_invalid_id(123123)); // 123 twice
        assert!(is_invalid_id(11));
        assert!(is_invalid_id(22));
        assert!(is_invalid_id(99));
        assert!(is_invalid_id(1010));
        assert!(is_invalid_id(1188511885)); // 11885 twice
        assert!(is_invalid_id(222222)); // 222 twice
        assert!(is_invalid_id(446446)); // 446 twice
        assert!(is_invalid_id(38593859)); // 3859 twice
        
        assert!(!is_invalid_id(101)); // Not a repeat
        assert!(!is_invalid_id(123)); // Odd length
        assert!(!is_invalid_id(1234)); // Not a repeat
        assert!(!is_invalid_id(0101)); // Would have leading zero (but this is 101)
    }

    #[test]
    fn test_example() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124";
        
        assert_eq!(sum_invalid_ids(input), 1227775554);
    }
    
    #[test]
    fn test_individual_ranges() {
        assert_eq!(sum_invalid_ids("11-22"), 11 + 22); // 11 and 22
        assert_eq!(sum_invalid_ids("95-115"), 99); // only 99
        assert_eq!(sum_invalid_ids("998-1012"), 1010); // only 1010
    }
}
