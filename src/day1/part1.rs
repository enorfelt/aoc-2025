use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day1/input.dat")
        .expect("Failed to read input file");
    
    let password = calculate_password(&input);
    println!("Day 1 - Part 1: The password is {}", password);
}

fn calculate_password(input: &str) -> usize {
    let mut position = 50; // Start at 50
    let mut zero_count = 0;
    
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        
        // Parse the direction and distance
        let direction = &line[0..1];
        let distance: i32 = line[1..].parse().expect("Failed to parse distance");
        
        // Apply the rotation
        match direction {
            "L" => {
                // Left rotation (toward lower numbers)
                position = (position - distance).rem_euclid(100);
            }
            "R" => {
                // Right rotation (toward higher numbers)
                position = (position + distance).rem_euclid(100);
            }
            _ => panic!("Unknown direction: {}", direction),
        }
        
        // Check if we're at 0
        if position == 0 {
            zero_count += 1;
        }
    }
    
    zero_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        
        assert_eq!(calculate_password(input), 3);
    }
    
    #[test]
    fn test_wraparound() {
        // Test left wraparound: 5 - 10 should give 95
        let mut pos: i32 = 5;
        pos = (pos - 10).rem_euclid(100);
        assert_eq!(pos, 95);
        
        // Test right wraparound: 95 + 5 should give 0
        pos = (pos + 5).rem_euclid(100);
        assert_eq!(pos, 0);
    }
}
