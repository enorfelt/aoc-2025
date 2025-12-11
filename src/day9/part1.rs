const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let area = largest_rectangle_area(INPUT);
    println!("Day 9 - Part 1: Largest rectangle area = {}", area);
}

fn largest_rectangle_area(input: &str) -> i64 {
    let tiles = parse_tiles(input);
    
    if tiles.len() < 2 {
        return 0;
    }
    
    let mut max_area = 0;
    
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            let (x1, y1) = tiles[i];
            let (x2, y2) = tiles[j];
            // Calculate area including both corner tiles
            let width = (x2 - x1).abs() + 1;
            let height = (y2 - y1).abs() + 1;
            let area = width * height;
            max_area = max_area.max(area);
        }
    }
    
    max_area
}

fn parse_tiles(input: &str) -> Vec<(i64, i64)> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split(',').collect();
            let x = parts[0].trim().parse().expect("Invalid x coordinate");
            let y = parts[1].trim().parse().expect("Invalid y coordinate");
            (x, y)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";

    #[test]
    fn test_example() {
        assert_eq!(largest_rectangle_area(EXAMPLE), 50);
    }
}