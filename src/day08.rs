use bitvec::prelude::*;
use itertools::Itertools;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn distance_squared(&self, other: &Point) -> i64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);

        if root_x != root_y {
            // Union by size: attach smaller tree under root of larger tree
            if self.size[root_x] < self.size[root_y] {
                self.parent[root_x] = root_y;
                self.size[root_y] += self.size[root_x];
            } else {
                self.parent[root_y] = root_x;
                self.size[root_x] += self.size[root_y];
            }
        }
    }

    fn get_component_sizes(&mut self) -> Vec<usize> {
        (0..self.parent.len())
            .map(|i| self.find(i))
            .counts()
            .values()
            .cloned()
            .sorted_by(|a, b| b.cmp(a))
            .collect()
    }
}

fn parse_points(input: &str) -> Vec<Point> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let coords: Vec<i64> = line
                .split(',')
                .map(|s| {
                    s.trim().parse().expect("Failed to parse coordinate")
                })
                .collect();
            Point {
                x: coords[0],
                y: coords[1],
                z: coords[2],
            }
        })
        .collect()
}

// Optimization for Part 1: Get only the k smallest edges without sorting all N^2 edges
// We use a Max-Heap of size k to maintain the smallest k edges seen so far.
fn get_k_smallest_edges(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    // Heap stores (dist, i, j). We want a MaxHeap so we can pop the largest of the "smallest k".
    let mut heap = BinaryHeap::with_capacity(k + 1);
    let n = points.len();

    for i in 0..n {
        for j in (i + 1)..n {
            let dist = points[i].distance_squared(&points[j]);

            if heap.len() < k {
                heap.push((dist, i, j));
            } else {
                // Peek at the largest distance in our current selection
                if let Some(&(max_dist, _, _)) = heap.peek() {
                    if dist < max_dist {
                        heap.pop();
                        heap.push((dist, i, j));
                    }
                }
            }
        }
    }

    // Convert to vector and sort by distance (and indices for stability)
    let mut edges = heap.into_vec();
    // Sort logic: Distance asc, then i asc, then j asc
    edges.sort_by(|a, b| {
        a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2))
    });

    edges
}

// Optimization for Part 2: Use Prim's Algorithm to find MST in O(V^2) instead of O(V^2 log V)
// Returns the endpoints of the "last" edge that would complete the graph in a Kruskal's run.
// This corresponds to the edge in the MST with the maximum weight (and largest indices tie-break).
fn solve_part_two_prim(points: &[Point]) -> i64 {
    let n = points.len();
    if n < 2 {
        return 1;
    }

    // Prim's Algorithm state
    let mut min_dists = vec![i64::MAX; n];
    let mut parent = vec![0; n];
    let mut visited = bitvec![0; n]; // Use BitVec for memory efficiency
    let mut mst_edges = Vec::with_capacity(n - 1);

    // Start at node 0
    min_dists[0] = 0;

    for _ in 0..n {
        // Find unvisited node with smallest distance to the tree
        // Linear scan is O(N), total O(N^2) which is optimal for dense graphs
        let mut u = usize::MAX;
        let mut current_min_dist = i64::MAX;

        for i in 0..n {
            if !visited[i] && min_dists[i] < current_min_dist {
                current_min_dist = min_dists[i];
                u = i;
            }
        }

        if u == usize::MAX {
            break; // All reachable nodes visited
        }

        visited.set(u, true);

        // If not root, add the edge (parent[u], u) to our MST list
        if u != 0 {
            // Ensure tuple is (min, max) for consistent sorting later
            let (p1, p2) = if parent[u] < u {
                (parent[u], u)
            } else {
                (u, parent[u])
            };
            mst_edges.push((current_min_dist, p1, p2));
        }

        // Update neighbors
        for v in 0..n {
            if !visited[v] {
                let d = points[u].distance_squared(&points[v]);
                if d < min_dists[v] {
                    min_dists[v] = d;
                    parent[v] = u;
                }
            }
        }
    }

    // To replicate Kruskal's "last edge added" behavior exactly:
    // Sort the N-1 MST edges and pick the last one.
    // Kruskal's processes edges in order. The edge that finally connects the components
    // is the largest edge in the MST. If there are ties, it's the one appearing last in sort order.
    if let Some((_, i, j)) = mst_edges
        .iter()
        .max_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)))
    {
        points[*i].x * points[*j].x
    } else {
        1
    }
}

pub fn part_one(input: &str) -> i64 {
    let points = parse_points(input);

    // Original logic: "For the actual problem: make 1000 attempts... For the example (20 points): make 10"
    let attempts = if points.len() == 20 { 10 } else { 1000 };

    // Optimized: Only finding top K edges
    let edges = get_k_smallest_edges(&points, attempts);

    let mut uf = UnionFind::new(points.len());
    for &(_dist, i, j) in &edges {
        // Note: The loop count is implicitly capped by `edges.len()` which is `attempts`.
        // The original code checked find(i) != find(j) inside the loop.
        let root_i = uf.find(i);
        let root_j = uf.find(j);
        if root_i != root_j {
            uf.union(i, j);
        }
    }

    let sizes = uf.get_component_sizes();

    if sizes.len() >= 3 {
        sizes[0] as i64 * sizes[1] as i64 * sizes[2] as i64
    } else if sizes.len() == 2 {
        sizes[0] as i64 * sizes[1] as i64
    } else if sizes.len() == 1 {
        sizes[0] as i64
    } else {
        1
    }
}

pub fn part_two(input: &str) -> i64 {
    let points = parse_points(input);
    // Optimized: Use Prim's algorithm to compute MST directly without sorting O(N^2) edges.
    solve_part_two_prim(&points)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(8, 1);
        assert_eq!(part_one(&input1), 40);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(8, 2);
        assert_eq!(part_two(&input2), 25272);
    }
}
