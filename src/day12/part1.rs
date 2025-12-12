use std::collections::HashSet;

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let count = count_fitting_regions(INPUT);
    println!("Day 12 - Part 1: Regions that can fit all presents = {}", count);
}

type Point = (i32, i32);
type Shape = Vec<Point>;

fn count_fitting_regions(input: &str) -> usize {
    let (shapes, regions) = parse_input(input);
    
    // Generate all transformations for each shape
    let transformed_shapes: Vec<Vec<Shape>> = shapes
        .iter()
        .map(|shape| generate_transformations(shape))
        .collect();
    
    regions
        .iter()
        .filter(|(width, height, counts)| {
            can_fit_all(*width, *height, counts, &transformed_shapes)
        })
        .count()
}

fn parse_input(input: &str) -> (Vec<Shape>, Vec<(usize, usize, Vec<usize>)>) {
    let mut shapes = Vec::new();
    let mut regions = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;
    
    // Parse shapes
    while i < lines.len() {
        let line = lines[i].trim();
        
        // Check if this is a shape definition (ends with :)
        if line.ends_with(':') {
            i += 1;
            let mut shape = Vec::new();
            let mut y = 0;
            
            // Read shape lines until empty line or next shape/region
            while i < lines.len() {
                let shape_line = lines[i];
                
                // Stop if we hit an empty line or a line with ':' or 'x'
                if shape_line.trim().is_empty() || 
                   shape_line.contains(':') || 
                   shape_line.contains('x') {
                    break;
                }
                
                for (x, ch) in shape_line.chars().enumerate() {
                    if ch == '#' {
                        shape.push((x as i32, y as i32));
                    }
                }
                y += 1;
                i += 1;
            }
            
            shapes.push(normalize_shape(&shape));
        } else if line.contains('x') && line.contains(':') {
            // This is a region definition
            let parts: Vec<&str> = line.split(':').collect();
            let dims: Vec<usize> = parts[0]
                .trim()
                .split('x')
                .map(|s| s.parse().unwrap())
                .collect();
            
            let counts: Vec<usize> = parts[1]
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            
            regions.push((dims[0], dims[1], counts));
            i += 1;
        } else {
            i += 1;
        }
    }
    
    (shapes, regions)
}

fn normalize_shape(shape: &[Point]) -> Shape {
    if shape.is_empty() {
        return Vec::new();
    }
    
    let min_x = shape.iter().map(|(x, _)| *x).min().unwrap();
    let min_y = shape.iter().map(|(_, y)| *y).min().unwrap();
    
    let mut normalized: Vec<_> = shape
        .iter()
        .map(|(x, y)| (x - min_x, y - min_y))
        .collect();
    normalized.sort();
    normalized
}

fn rotate_90(shape: &Shape) -> Shape {
    normalize_shape(&shape.iter().map(|(x, y)| (-*y, *x)).collect::<Vec<_>>())
}

fn flip_horizontal(shape: &Shape) -> Shape {
    normalize_shape(&shape.iter().map(|(x, y)| (-*x, *y)).collect::<Vec<_>>())
}

fn generate_transformations(shape: &Shape) -> Vec<Shape> {
    let mut transformations = HashSet::new();
    let mut current = shape.clone();
    
    // 4 rotations
    for _ in 0..4 {
        transformations.insert(current.clone());
        transformations.insert(flip_horizontal(&current));
        current = rotate_90(&current);
    }
    
    transformations.into_iter().collect()
}

fn can_fit_all(width: usize, height: usize, counts: &[usize], transformed_shapes: &[Vec<Shape>]) -> bool {
    let mut grid = vec![vec![false; width]; height];
    let mut presents = Vec::new();
    let total_area = width * height;
    let mut required_area = 0;
    
    for (shape_idx, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            presents.push(shape_idx);
            required_area += transformed_shapes[shape_idx][0].len();
        }
    }
    
    // Quick check: do we have enough space?
    if required_area > total_area {
        return false;
    }
    
    // For large problems, use greedy placement
    if presents.len() > 10 || width * height > 500 {
        return greedy_fit(&mut grid, &presents, transformed_shapes);
    }
    
    // For small problems, use exact backtracking
    backtrack_all_positions(&mut grid, &presents, 0, transformed_shapes)
}

fn greedy_fit(
    grid: &mut Vec<Vec<bool>>,
    presents: &[usize],
    transformed_shapes: &[Vec<Shape>],
) -> bool {
    // Try to place each piece greedily at the first available position
    for &shape_idx in presents {
        let mut placed = false;
        
        // Try each transformation
        for transformation in &transformed_shapes[shape_idx] {
            if placed {
                break;
            }
            
            // Try positions in order
            for y in 0..grid.len() {
                if placed {
                    break;
                }
                for x in 0..grid[0].len() {
                    if can_place(grid, transformation, x as i32, y as i32) {
                        place(grid, transformation, x as i32, y as i32, true);
                        placed = true;
                        break;
                    }
                }
            }
        }
        
        if !placed {
            return false; // Couldn't place this piece
        }
    }
    
    true
}

fn backtrack_all_positions(
    grid: &mut Vec<Vec<bool>>,
    presents: &[usize],
    present_idx: usize,
    transformed_shapes: &[Vec<Shape>],
) -> bool {
    if present_idx >= presents.len() {
        return true;
    }
    
    let shape_idx = presents[present_idx];
    let height = grid.len();
    let width = grid[0].len();
    
    // Try each transformation
    for transformation in &transformed_shapes[shape_idx] {
        // Try all positions
        for y in 0..height {
            for x in 0..width {
                if can_place(grid, transformation, x as i32, y as i32) {
                    place(grid, transformation, x as i32, y as i32, true);
                    
                    if backtrack_all_positions(grid, presents, present_idx + 1, transformed_shapes) {
                        return true;
                    }
                    
                    place(grid, transformation, x as i32, y as i32, false);
                }
            }
        }
    }
    
    false
}

fn find_first_empty(grid: &[Vec<bool>]) -> (usize, usize) {
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if !cell {
                return (x, y);
            }
        }
    }
    (grid[0].len(), 0)
}

fn can_place(grid: &[Vec<bool>], shape: &Shape, x: i32, y: i32) -> bool {
    let height = grid.len() as i32;
    let width = grid[0].len() as i32;
    
    for (dx, dy) in shape {
        let nx = x + dx;
        let ny = y + dy;
        
        if nx < 0 || ny < 0 || nx >= width || ny >= height {
            return false;
        }
        
        if grid[ny as usize][nx as usize] {
            return false;
        }
    }
    
    true
}

fn place(grid: &mut Vec<Vec<bool>>, shape: &Shape, x: i32, y: i32, occupied: bool) {
    for (dx, dy) in shape {
        let nx = (x + dx) as usize;
        let ny = (y + dy) as usize;
        grid[ny][nx] = occupied;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";
        assert_eq!(count_fitting_regions(input), 2);
    }
}