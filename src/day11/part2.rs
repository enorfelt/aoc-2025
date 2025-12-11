use std::collections::HashMap;

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let count = count_paths_with_required(INPUT, "svr", "out", &["dac", "fft"]);
    println!("Day 11 - Part 2: Paths from 'svr' to 'out' via dac and fft = {}", count);
}

fn count_paths_with_required(input: &str, start: &str, end: &str, required: &[&str]) -> u64 {
    let graph = parse_graph(input);
    // State: (node, bitmask of visited required nodes)
    let mut memo: HashMap<(&str, u8), u64> = HashMap::new();
    
    let initial_mask = get_required_mask(start, required);
    count_paths_dfs(start, end, required, initial_mask, &graph, &mut memo)
}

fn parse_graph(input: &str) -> HashMap<&str, Vec<&str>> {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        
        let parts: Vec<&str> = line.split(':').collect();
        let node = parts[0].trim();
        let outputs: Vec<&str> = parts[1]
            .split_whitespace()
            .collect();
        
        graph.insert(node, outputs);
    }
    
    graph
}

fn get_required_mask(node: &str, required: &[&str]) -> u8 {
    let mut mask = 0u8;
    for (i, &req) in required.iter().enumerate() {
        if node == req {
            mask |= 1 << i;
        }
    }
    mask
}

fn count_paths_dfs<'a>(
    node: &'a str,
    end: &str,
    required: &[&str],
    visited_mask: u8,
    graph: &HashMap<&'a str, Vec<&'a str>>,
    memo: &mut HashMap<(&'a str, u8), u64>,
) -> u64 {
    // Base case: reached the destination
    if node == end {
        // Check if all required nodes have been visited
        let all_required = (1u8 << required.len()) - 1;
        return if visited_mask == all_required { 1 } else { 0 };
    }
    
    // Check memo
    if let Some(&count) = memo.get(&(node, visited_mask)) {
        return count;
    }
    
    // Get outputs for this node
    let outputs = match graph.get(node) {
        Some(outputs) => outputs,
        None => return 0, // Dead end
    };
    
    // Sum paths through all outputs
    let mut total = 0;
    for &next in outputs {
        let next_mask = visited_mask | get_required_mask(next, required);
        total += count_paths_dfs(next, end, required, next_mask, graph, memo);
    }
    
    memo.insert((node, visited_mask), total);
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";
        assert_eq!(count_paths_with_required(input, "svr", "out", &["dac", "fft"]), 2);
    }
}