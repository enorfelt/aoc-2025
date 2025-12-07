use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day2/input.dat")
        .expect("Failed to read input file");
    
    let sum = sum_invalid_ids(&input);
    println!("Day 2 - Part 2: Sum of invalid IDs is {}", sum);
}

fn is_invalid_id(num: u64) -> bool {
    let s = num.to_string();
    let len = s.len();
    
    // Try all possible pattern lengths (from 1 to len/2)
    // Pattern must repeat at least twice
    for pattern_len in 1..=len/2 {
        // Check if the entire number is made up of this pattern repeated
        if len % pattern_len == 0 {
            let pattern = &s[..pattern_len];
            
            // Check if pattern has leading zeros
            if pattern.starts_with('0') {
                continue;
            }
            
            let repetitions = len / pattern_len;
            if repetitions >= 2 {
                // Check if entire string is this pattern repeated
                let mut all_match = true;
                for i in 0..repetitions {
                    let start = i * pattern_len;
                    let end = start + pattern_len;
                    if &s[start..end] != pattern {
                        all_match = false;
                        break;
                    }
                }
                
                if all_match {
                    return true;
                }
            }
        }
    }
    
    false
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
        // Part 1 examples (repeated exactly twice)
        assert!(is_invalid_id(55)); // 5 twice
        assert!(is_invalid_id(6464)); // 64 twice
        assert!(is_invalid_id(123123)); // 123 twice
        assert!(is_invalid_id(11));
        assert!(is_invalid_id(22));
        assert!(is_invalid_id(99));
        assert!(is_invalid_id(1010));
        
        // Part 2 new examples (repeated more than twice)
        assert!(is_invalid_id(111)); // 1 three times
        assert!(is_invalid_id(999)); // 9 three times
        assert!(is_invalid_id(12341234)); // 1234 two times
        assert!(is_invalid_id(123123123)); // 123 three times
        assert!(is_invalid_id(1212121212)); // 12 five times
        assert!(is_invalid_id(1111111)); // 1 seven times
        assert!(is_invalid_id(565656)); // 56 three times
        assert!(is_invalid_id(824824824)); // 824 three times
        assert!(is_invalid_id(2121212121)); // 21 five times
        
        assert!(!is_invalid_id(101)); // Not a repeat
        assert!(!is_invalid_id(1234)); // Not a repeat
        assert!(!is_invalid_id(112)); // Not a complete repeat
    }

    #[test]
    fn test_example() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124";
        
        assert_eq!(sum_invalid_ids(input), 4174379265);
    }
    
    #[test]
    fn test_individual_ranges() {
        assert_eq!(sum_invalid_ids("11-22"), 11 + 22); // 11 and 22
        assert_eq!(sum_invalid_ids("95-115"), 99 + 111); // 99 and 111
        assert_eq!(sum_invalid_ids("998-1012"), 999 + 1010); // 999 and 1010
        assert_eq!(sum_invalid_ids("565653-565659"), 565656); // only 565656
    }
}
