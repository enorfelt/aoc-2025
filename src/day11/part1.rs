use std::collections::HashMap;

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
    let count = count_paths(INPUT);
    println!("Day 11 - Part 1: Paths from 'you' to 'out' = {}", count);
}

fn count_paths(input: &str) -> u64 {
    let graph = parse_graph(input);
    let mut memo: HashMap<&str, u64> = HashMap::new();
    count_paths_dfs("you", &graph, &mut memo)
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

fn count_paths_dfs<'a>(
    node: &'a str,
    graph: &HashMap<&'a str, Vec<&'a str>>,
    memo: &mut HashMap<&'a str, u64>,
) -> u64 {
    // Base case: reached the destination
    if node == "out" {
        return 1;
    }
    
    // Check memo
    if let Some(&count) = memo.get(node) {
        return count;
    }
    
    // Get outputs for this node
    let outputs = match graph.get(node) {
        Some(outputs) => outputs,
        None => return 0, // Dead end (no outputs defined)
    };
    
    // Sum paths through all outputs
    let mut total = 0;
    for &next in outputs {
        total += count_paths_dfs(next, graph, memo);
    }
    
    memo.insert(node, total);
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
        assert_eq!(count_paths(input), 5);
    }
}