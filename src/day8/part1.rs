use std::{cmp::Ordering, collections::{BinaryHeap, HashMap}};

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
	let product = compute_circuit_product(INPUT, 1000);
	println!(
		"Day 8 - Part 1: Product of three largest circuits = {}",
		product
	);
}

fn compute_circuit_product(input: &str, pair_limit: usize) -> u128 {
	let points = parse_points(input);
	if points.is_empty() {
		return 0;
	}

	let pairs = select_k_closest_pairs(&points, pair_limit);
	let mut dsu = DisjointSet::new(points.len());

	for pair in pairs {
		dsu.union(pair.i, pair.j);
	}

	let mut sizes: Vec<u128> = dsu
		.component_sizes()
		.into_iter()
		.map(|size| size as u128)
		.collect();

	if sizes.len() < 3 {
		while sizes.len() < 3 {
			sizes.push(1);
		}
	}

	sizes.sort_unstable_by(|a, b| b.cmp(a));
	sizes.iter().take(3).product()
}

pub(crate) fn parse_points(input: &str) -> Vec<[i64; 3]> {
	input
		.lines()
		.filter(|line| !line.trim().is_empty())
		.map(|line| {
			let coords: Vec<i64> = line
				.split(',')
				.map(|v| v.trim().parse().expect("Invalid coordinate"))
				.collect();
			assert!(coords.len() == 3, "Each line must contain three coordinates");
			[coords[0], coords[1], coords[2]]
		})
		.collect()
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Pair {
	dist: i128,
	i: usize,
	j: usize,
}

impl Ord for Pair {
	fn cmp(&self, other: &Self) -> Ordering {
		self.dist
			.cmp(&other.dist)
			.then_with(|| self.i.cmp(&other.i))
			.then_with(|| self.j.cmp(&other.j))
	}
}

impl PartialOrd for Pair {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

fn select_k_closest_pairs(points: &[[i64; 3]], pair_limit: usize) -> Vec<Pair> {
	let n = points.len();
	if n < 2 || pair_limit == 0 {
		return Vec::new();
	}

	let total_pairs = n * (n - 1) / 2;
	let limit = pair_limit.min(total_pairs);

	let mut heap: BinaryHeap<Pair> = BinaryHeap::new();

	for i in 0..n {
		for j in (i + 1)..n {
			let dist = squared_distance(points[i], points[j]);
			let pair = Pair { dist, i, j };

			if heap.len() < limit {
				heap.push(pair);
			} else if let Some(top) = heap.peek() {
				if pair.dist < top.dist
					|| (pair.dist == top.dist && compare_pair(&pair, top) == Ordering::Less)
				{
					heap.pop();
					heap.push(pair);
				}
			}
		}
	}

	let mut result: Vec<Pair> = heap.into_vec();
	result.sort_unstable_by(|a, b| {
		a.dist
			.cmp(&b.dist)
			.then_with(|| a.i.cmp(&b.i))
			.then_with(|| a.j.cmp(&b.j))
	});
	result
}

fn compare_pair(a: &Pair, b: &Pair) -> Ordering {
	a.i.cmp(&b.i).then_with(|| a.j.cmp(&b.j))
}

pub(crate) fn squared_distance(a: [i64; 3], b: [i64; 3]) -> i128 {
	let dx = a[0] as i128 - b[0] as i128;
	let dy = a[1] as i128 - b[1] as i128;
	let dz = a[2] as i128 - b[2] as i128;
	dx * dx + dy * dy + dz * dz
}

struct DisjointSet {
	parent: Vec<usize>,
	size: Vec<usize>,
}

impl DisjointSet {
	fn new(n: usize) -> Self {
		Self {
			parent: (0..n).collect(),
			size: vec![1; n],
		}
	}

	fn find(&mut self, x: usize) -> usize {
		if self.parent[x] != x {
			let root = self.find(self.parent[x]);
			self.parent[x] = root;
		}
		self.parent[x]
	}

	fn union(&mut self, a: usize, b: usize) {
		let root_a = self.find(a);
		let root_b = self.find(b);

		if root_a == root_b {
			return;
		}

		if self.size[root_a] < self.size[root_b] {
			self.parent[root_a] = root_b;
			self.size[root_b] += self.size[root_a];
		} else {
			self.parent[root_b] = root_a;
			self.size[root_a] += self.size[root_b];
		}
	}

	fn component_sizes(&mut self) -> Vec<usize> {
		for node in 0..self.parent.len() {
			self.find(node);
		}

	let mut counts = HashMap::new();
		for &root in &self.parent {
			*counts.entry(root).or_insert(0usize) += 1;
		}
		counts.into_values().collect()
	}
}

#[cfg(test)]
mod tests {
	use super::compute_circuit_product;

	const SAMPLE: &str = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

	#[test]
	fn example_small_connection_count() {
		assert_eq!(compute_circuit_product(SAMPLE, 10), 40);
	}
}