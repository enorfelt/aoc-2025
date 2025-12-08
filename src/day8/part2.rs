use crate::day8::part1::{parse_points, squared_distance};

const INPUT: &str = include_str!("input.dat");

pub fn solve() {
	let product = final_connection_product(INPUT);
	println!("Day 8 - Part 2: Final connection product = {}", product);
}

fn final_connection_product(input: &str) -> i128 {
	let points = parse_points_wrapper(input);
	if points.len() < 2 {
		return 0;
	}

	let mut pairs = generate_all_pairs(&points);
	pairs.sort_unstable_by(|a, b| {
		a.dist
			.cmp(&b.dist)
			.then_with(|| a.i.cmp(&b.i))
			.then_with(|| a.j.cmp(&b.j))
	});

	let mut dsu = DisjointSet::new(points.len());
	let mut last_pair = (0usize, 0usize);

	for pair in pairs {
		if dsu.union(pair.i, pair.j) {
			last_pair = (pair.i, pair.j);
			if dsu.component_count == 1 {
				break;
			}
		}
	}

	let (i, j) = last_pair;
	points[i][0] as i128 * points[j][0] as i128
}

fn parse_points_wrapper(input: &str) -> Vec<[i64; 3]> {
	parse_points(input)
}

#[derive(Clone, Copy)]
struct Pair {
	dist: i128,
	i: usize,
	j: usize,
}

fn generate_all_pairs(points: &[[i64; 3]]) -> Vec<Pair> {
	let n = points.len();
	let mut result = Vec::with_capacity(n * (n - 1) / 2);
	for i in 0..n {
		for j in (i + 1)..n {
			let dist = squared_distance(points[i], points[j]);
			result.push(Pair { dist, i, j });
		}
	}
	result
}

struct DisjointSet {
	parent: Vec<usize>,
	size: Vec<usize>,
	component_count: usize,
}

impl DisjointSet {
	fn new(n: usize) -> Self {
		Self {
			parent: (0..n).collect(),
			size: vec![1; n],
			component_count: n,
		}
	}

	fn find(&mut self, x: usize) -> usize {
		if self.parent[x] != x {
			let root = self.find(self.parent[x]);
			self.parent[x] = root;
		}
		self.parent[x]
	}

	fn union(&mut self, a: usize, b: usize) -> bool {
		let root_a = self.find(a);
		let root_b = self.find(b);

		if root_a == root_b {
			return false;
		}

		if self.size[root_a] < self.size[root_b] {
			self.parent[root_a] = root_b;
			self.size[root_b] += self.size[root_a];
		} else {
			self.parent[root_b] = root_a;
			self.size[root_a] += self.size[root_b];
		}

		self.component_count -= 1;
		true
	}
}

#[cfg(test)]
mod tests {
	use super::final_connection_product;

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
	fn example_final_connection_product() {
		assert_eq!(final_connection_product(SAMPLE), 25_272);
	}
}