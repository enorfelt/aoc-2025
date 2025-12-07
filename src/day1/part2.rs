use std::fs;

pub fn solve() {
    let input = fs::read_to_string("src/day1/input.dat")
        .expect("Failed to read input file");
    
    let password = calculate_password_with_clicks(&input);
    println!("Day 1 - Part 2: The password is {}", password);
}

fn calculate_password_with_clicks(input: &str) -> usize {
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
        
        let new_position = match direction {
            "L" => (position - distance).rem_euclid(100),
            "R" => (position + distance).rem_euclid(100),
            _ => panic!("Unknown direction: {}", direction),
        };
        
        // Count how many times we pass through 0 during this rotation
        zero_count += count_zeros_during_rotation(position, new_position, distance, direction);
        
        position = new_position;
    }
    
    zero_count
}

fn count_zeros_during_rotation(start: i32, end: i32, distance: i32, direction: &str) -> usize {
    let mut count = 0;
    
    // How many complete rotations around the dial (0-99)?
    let full_rotations = distance / 100;
    count += full_rotations as usize;
    
    // Check if we cross 0 in the remaining partial rotation
    let remaining = distance % 100;
    
    if remaining > 0 {
        match direction {
            "L" => {
                // Moving left (decreasing numbers)
                // We cross 0 if we wrap around (start < remaining)
                // But only count if we don't start at 0
                if start > 0 && start < remaining {
                    count += 1;
                } else if start == 0 && end == 0 {
                    // Special case: if we start at 0 and end at 0, we made a full rotation
                    // This is already counted in full_rotations
                } else if end == 0 {
                    // We land exactly on 0
                    count += 1;
                }
            }
            "R" => {
                // Moving right (increasing numbers)
                // We cross 0 if we wrap around (start + remaining >= 100)
                // But only count if we don't start at 0
                if start > 0 && start + remaining >= 100 {
                    count += 1;
                } else if end == 0 && start != 0 {
                    // We land exactly on 0 (and didn't start there)
                    count += 1;
                }
            }
            _ => {}
        }
    }
    
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part2() {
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
        
        assert_eq!(calculate_password_with_clicks(input), 6);
    }
    
    #[test]
    fn test_single_rotation() {
        // Start at 50, R1000 should cross 0 ten times
        let pos = 50;
        let zeros = count_zeros_during_rotation(pos, (pos + 1000).rem_euclid(100), 1000, "R");
        assert_eq!(zeros, 10);
    }
    
    #[test]
    fn test_rotation_details() {
        // L68 from 50 should cross 0 once (50 -> 82, wrapping through 0)
        let zeros = count_zeros_during_rotation(50, 82, 68, "L");
        assert_eq!(zeros, 1);
        
        // R48 from 52 should land on 0
        let zeros = count_zeros_during_rotation(52, 0, 48, "R");
        assert_eq!(zeros, 1);
        
        // R60 from 95 should cross 0 once (95 -> 55, wrapping through 0)
        let zeros = count_zeros_during_rotation(95, 55, 60, "R");
        assert_eq!(zeros, 1);
    }
}
