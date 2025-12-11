use std::collections::{BTreeMap, BTreeSet};

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let area = largest_valid_rectangle_area(INPUT);
    println!("Day 9 - Part 2: Largest valid rectangle area = {}", area);
}

fn largest_valid_rectangle_area(input: &str) -> i64 {
    let red_tiles = parse_tiles(input);
    
    if red_tiles.len() < 2 {
        return 0;
    }
    
    // Build edges from polygon vertices
    let edges = build_edges(&red_tiles);
    
    // Get all unique y-coordinates
    let mut y_set: BTreeSet<i64> = BTreeSet::new();
    for &(_, y) in &red_tiles {
        y_set.insert(y);
    }
    let y_coords: Vec<i64> = y_set.into_iter().collect();
    
    // Build slabs with correct interval computation
    let slabs = build_slabs(&y_coords, &edges);
    
    let mut max_area: i64 = 0;
    let n = red_tiles.len();
    
    // Check all pairs of red tiles
    for i in 0..n {
        for j in (i + 1)..n {
            let (x1, y1) = red_tiles[i];
            let (x2, y2) = red_tiles[j];
            
            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);
            
            let width = max_x - min_x + 1;
            let height = max_y - min_y + 1;
            let area = width * height;
            
            if area <= max_area {
                continue;
            }
            
            if is_rectangle_valid(min_x, min_y, max_x, max_y, &slabs) {
                max_area = area;
            }
        }
    }
    
    max_area
}

#[derive(Debug, Clone)]
struct Edge {
    is_horizontal: bool,
    coord: i64,      // y for horizontal, x for vertical
    start: i64,      // x_min or y_min
    end: i64,        // x_max or y_max
}

#[derive(Debug, Clone)]
struct Slab {
    y_start: i64,
    y_end: i64,
    intervals: Vec<(i64, i64)>,
}

fn build_edges(vertices: &[(i64, i64)]) -> Vec<Edge> {
    let mut edges = Vec::new();
    
    for i in 0..vertices.len() {
        let next = (i + 1) % vertices.len();
        let (x1, y1) = vertices[i];
        let (x2, y2) = vertices[next];
        
        if y1 == y2 {
            edges.push(Edge {
                is_horizontal: true,
                coord: y1,
                start: x1.min(x2),
                end: x1.max(x2),
            });
        } else if x1 == x2 {
            edges.push(Edge {
                is_horizontal: false,
                coord: x1,
                start: y1.min(y2),
                end: y1.max(y2),
            });
        }
    }
    
    edges
}

fn build_slabs(y_coords: &[i64], edges: &[Edge]) -> BTreeMap<i64, Slab> {
    let mut slabs = BTreeMap::new();
    
    if y_coords.is_empty() {
        return slabs;
    }
    
    for i in 0..y_coords.len() {
        let y = y_coords[i];
        let y_next = if i + 1 < y_coords.len() { y_coords[i + 1] } else { y + 1 };
        
        // Compute intervals at boundary y
        let intervals = compute_intervals_ray_cast(y, edges, true);
        if !intervals.is_empty() {
            slabs.insert(y, Slab {
                y_start: y,
                y_end: y,
                intervals,
            });
        }
        
        // Compute intervals for interior y values
        if y + 1 < y_next {
            let intervals = compute_intervals_ray_cast(y + 1, edges, false);
            if !intervals.is_empty() {
                slabs.insert(y + 1, Slab {
                    y_start: y + 1,
                    y_end: y_next - 1,
                    intervals,
                });
            }
        }
    }
    
    slabs
}

/// Compute valid x-intervals at a y-coordinate using ray casting
fn compute_intervals_ray_cast(y: i64, edges: &[Edge], is_boundary: bool) -> Vec<(i64, i64)> {
    // Collect all x-coordinates where something interesting happens
    let mut x_coords: BTreeSet<i64> = BTreeSet::new();
    
    for edge in edges {
        if edge.is_horizontal && edge.coord == y {
            x_coords.insert(edge.start);
            x_coords.insert(edge.end);
        } else if !edge.is_horizontal {
            if is_boundary {
                if edge.start <= y && y <= edge.end {
                    x_coords.insert(edge.coord);
                }
            } else {
                if edge.start < y && y < edge.end {
                    x_coords.insert(edge.coord);
                }
            }
        }
    }
    
    if x_coords.is_empty() {
        return Vec::new();
    }
    
    let x_list: Vec<i64> = x_coords.into_iter().collect();
    
    // For each pair of consecutive x-coordinates, check if the midpoint is inside
    let mut intervals: Vec<(i64, i64)> = Vec::new();
    
    // Check if points before first x are inside (they won't be for a closed polygon)
    // Check between consecutive x-coordinates
    for i in 0..x_list.len() {
        let x = x_list[i];
        
        // Check if this x-coordinate itself is valid (on boundary)
        if is_point_valid(x, y, edges) {
            // Start or extend an interval
            if intervals.is_empty() || intervals.last().unwrap().1 < x - 1 {
                intervals.push((x, x));
            } else {
                intervals.last_mut().unwrap().1 = x;
            }
        }
        
        // Check if the region between x and next x is valid
        if i + 1 < x_list.len() {
            let next_x = x_list[i + 1];
            let mid_x = (x + next_x) / 2;
            if is_point_valid(mid_x, y, edges) {
                // Region from x to next_x is inside
                if intervals.is_empty() || intervals.last().unwrap().1 < x - 1 {
                    intervals.push((x, next_x));
                } else {
                    intervals.last_mut().unwrap().1 = next_x;
                }
            }
        }
    }
    
    merge_intervals(&mut intervals);
    intervals
}

/// Check if a point is valid (on boundary or inside polygon)
fn is_point_valid(px: i64, py: i64, edges: &[Edge]) -> bool {
    // First check if on any edge (boundary)
    for edge in edges {
        if edge.is_horizontal {
            if edge.coord == py && edge.start <= px && px <= edge.end {
                return true;
            }
        } else {
            if edge.coord == px && edge.start <= py && py <= edge.end {
                return true;
            }
        }
    }
    
    // Ray casting to check if inside
    // Cast ray from (px, py) to the left and count crossings
    // For a horizontal ray, we count how many vertical edges it crosses
    // Using the convention that we count edges where py is in (y_start, y_end]
    // (exclusive at bottom, inclusive at top) to handle corners correctly
    let mut crossings = 0;
    
    for edge in edges {
        if !edge.is_horizontal {
            // Vertical edge at x = edge.coord from y = edge.start to edge.end
            // Check if this edge is to the left of px and the ray crosses it
            if edge.coord < px {
                // Use half-open interval to avoid double-counting corners
                // Count if py is in (edge.start, edge.end] 
                if edge.start < py && py <= edge.end {
                    crossings += 1;
                }
            }
        }
    }
    
    crossings % 2 == 1
}

fn merge_intervals(intervals: &mut Vec<(i64, i64)>) {
    if intervals.is_empty() {
        return;
    }
    
    intervals.sort_by_key(|&(a, _)| a);
    
    let mut merged = Vec::new();
    let mut current = intervals[0];
    
    for &(start, end) in intervals.iter().skip(1) {
        if start <= current.1 + 1 {
            current.1 = current.1.max(end);
        } else {
            merged.push(current);
            current = (start, end);
        }
    }
    merged.push(current);
    
    *intervals = merged;
}

fn is_rectangle_valid(
    min_x: i64, min_y: i64, max_x: i64, max_y: i64,
    slabs: &BTreeMap<i64, Slab>,
) -> bool {
    let mut y = min_y;
    
    while y <= max_y {
        let slab = match slabs.range(..=y).next_back() {
            Some((_, s)) if s.y_start <= y && y <= s.y_end => s,
            _ => return false,
        };
        
        let contained = slab.intervals.iter().any(|&(int_start, int_end)| {
            int_start <= min_x && max_x <= int_end
        });
        
        if !contained {
            return false;
        }
        
        y = slab.y_end + 1;
    }
    
    true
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
        assert_eq!(largest_valid_rectangle_area(EXAMPLE), 24);
    }
}
