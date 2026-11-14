use itertools::Itertools;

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
            // Union by size: attach smaller tree under root of larger tree to keep height low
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
            let mut coords = line.split(',');
            let x = coords
                .next()
                .and_then(|s| s.trim().parse().ok())
                .expect("Failed to parse x");
            let y = coords
                .next()
                .and_then(|s| s.trim().parse().ok())
                .expect("Failed to parse y");
            let z = coords
                .next()
                .and_then(|s| s.trim().parse().ok())
                .expect("Failed to parse z");
            Point { x, y, z }
        })
        .collect()
}

// Part 1 optimization: Threshold-based filtering with small buffer for top-k selection.
// Keeps a small buffer of candidate edges, only tracking those below the current k-th smallest.
// Buffer compaction with select_nth_unstable happens a handful of times, as the threshold tightens quickly.
// This avoids storing and selecting over all n² edges, maintaining L1 cache locality.
#[allow(clippy::needless_range_loop)]
fn get_k_smallest_edges(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    let n = points.len();
    assert!(n <= 1024, "Point count must be <= 1024 for packing");
    if k == 0 || n < 2 {
        return Vec::new();
    }

    // Validate distance bounds: max distance² ≤ rx² + ry² + rz² where rx/ry/rz are coordinate ranges
    let span = |f: fn(&Point) -> i64| {
        let (lo, hi) =
            points.iter().fold((i64::MAX, i64::MIN), |(lo, hi), p| {
                (lo.min(f(p)), hi.max(f(p)))
            });
        lo.abs_diff(hi)
    };
    let (rx, ry, rz) = (span(|p| p.x), span(|p| p.y), span(|p| p.z));
    assert!(
        (rx as u128).pow(2) + (ry as u128).pow(2) + (rz as u128).pow(2)
            < 1u128 << 44,
        "Distance overflow: {rx}² + {ry}² + {rz}² >= 2^44"
    );

    let mut buf: Vec<u64> = Vec::with_capacity(2 * k);
    let mut threshold = u64::MAX;

    for i in 0..n {
        let pi = &points[i];
        for j in i + 1..n {
            let d = pi.distance_squared(&points[j]) as u64;
            let key = d << 20 | (i as u64) << 10 | j as u64;
            if key < threshold {
                buf.push(key);
                if buf.len() == 2 * k {
                    buf.select_nth_unstable(k - 1);
                    threshold = buf[k - 1];
                    buf.truncate(k);
                }
            }
        }
    }

    if buf.len() > k {
        buf.select_nth_unstable(k - 1);
        buf.truncate(k);
    }
    buf.sort_unstable();

    buf.iter()
        .map(|&e| {
            (
                (e >> 20) as i64,
                (e >> 10 & 1023) as usize,
                (e & 1023) as usize,
            )
        })
        .collect()
}

// Part 2 optimization: Fused compact Prim's algorithm with parallel arrays and swap_remove.
// Combines finding the minimum and relaxation into a single pass per iteration,
// and uses swap_remove to shrink the working set, halving the average iteration cost.
// Note: When edge distances tie, the order of swap_remove operations may cause this
// to select a different MST than Kruskal would. The maximum edge weight remains correct.
fn solve_part_two_prim(points: &[Point]) -> i64 {
    let n = points.len();
    if n < 2 {
        return 1;
    }

    let mut id: Vec<usize> = (1..n).collect();
    let mut xs: Vec<i64> = id.iter().map(|&i| points[i].x).collect();
    let mut ys: Vec<i64> = id.iter().map(|&i| points[i].y).collect();
    let mut zs: Vec<i64> = id.iter().map(|&i| points[i].z).collect();
    let mut best = vec![i64::MAX; n - 1];
    let mut par = vec![0usize; n - 1];

    let (mut ux, mut uy, mut uz, mut uid) =
        (points[0].x, points[0].y, points[0].z, 0usize);
    let mut max_edge = (i64::MIN, 0usize, 0usize);

    while !id.is_empty() {
        let (mut arg, mut arg_d) = (0, i64::MAX);
        for k in 0..id.len() {
            let dx = xs[k] - ux;
            let dy = ys[k] - uy;
            let dz = zs[k] - uz;
            let d = dx * dx + dy * dy + dz * dz;
            if d < best[k] {
                best[k] = d;
                par[k] = uid;
            }
            if best[k] < arg_d {
                arg_d = best[k];
                arg = k;
            }
        }

        let (p, v) = (par[arg], id[arg]);
        max_edge = max_edge.max((arg_d, p.min(v), p.max(v)));
        (ux, uy, uz, uid) = (xs[arg], ys[arg], zs[arg], v);

        id.swap_remove(arg);
        xs.swap_remove(arg);
        ys.swap_remove(arg);
        zs.swap_remove(arg);
        best.swap_remove(arg);
        par.swap_remove(arg);
    }

    points[max_edge.1].x * points[max_edge.2].x
}

pub fn part_one(input: &str) -> i64 {
    let points = parse_points(input);
    // For the example (20 points): make 10 attempts.
    // For the actual problem: make 1000 attempts.
    // This limits edge selection to the k smallest edges before running Kruskal.
    let attempts = if points.len() == 20 { 10 } else { 1000 };
    let edges = get_k_smallest_edges(&points, attempts);

    let mut uf = UnionFind::new(points.len());
    for &(_dist, i, j) in &edges {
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
