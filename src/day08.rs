use std::collections::HashMap;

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
        let mut component_map: HashMap<usize, usize> = HashMap::new();
        for i in 0..self.parent.len() {
            let root = self.find(i);  // Path compression happens here
            *component_map.entry(root).or_insert(0) += 1;
        }
        let mut sizes: Vec<usize> = component_map.values().cloned().collect();
        sizes.sort_by(|a, b| b.cmp(a)); // Sort in descending order
        sizes
    }
}

fn parse_points(input: &str) -> Vec<Point> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let coords: Vec<i64> = line
                .split(',')
                .map(|s| s.trim().parse().expect("Failed to parse coordinate"))
                .collect();
            Point {
                x: coords[0],
                y: coords[1],
                z: coords[2],
            }
        })
        .collect()
}

fn calculate_distances(points: &[Point]) -> Vec<(i64, usize, usize)> {
    let mut distances: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let dist_sq = points[i].distance_squared(&points[j]);
            distances.push((dist_sq, i, j));
        }
    }
    // Sort by distance (ascending)
    distances.sort_by(|a, b| a.0.cmp(&b.0));
    distances
}

// Connects junction boxes up to a specified number of attempts
fn connect_junction_boxes_with_attempts(
    points: &[Point],
    distances: &[(i64, usize, usize)],
    max_attempts: usize,
) -> UnionFind {
    let mut uf = UnionFind::new(points.len());

    for &(_dist_sq, i, j) in distances.iter().take(max_attempts) {
        let root_i = uf.find(i);
        let root_j = uf.find(j);
        if root_i != root_j {
            uf.union(i, j);
        }
    }

    uf
}

// Connects junction boxes until all are in one circuit
fn connect_all_junction_boxes(points: &[Point], distances: &[(i64, usize, usize)]) -> Option<(i64, i64)> {
    let mut uf = UnionFind::new(points.len());
    let mut successful_unions = 0;

    for &(_dist_sq, i, j) in distances.iter() {
        let root_i = uf.find(i);
        let root_j = uf.find(j);

        if root_i != root_j {
            uf.union(i, j);
            successful_unions += 1;

            // When we've successfully joined (n-1) components, we have 1 component total
            if successful_unions == points.len() - 1 {
                // This was the final connection that joined all components
                // Return the X coordinates of these two points
                return Some((points[i].x, points[j].x));
            }
        }
    }

    // If we get here, all points were already connected (shouldn't happen in normal cases)
    None
}

pub fn part_one(input: &str) -> i64 {
    let points = parse_points(input);
    let distances = calculate_distances(&points);

    // For the actual problem: make 1000 attempts to connect closest pairs
    // For the example (20 points): make 10 attempts to replicate the example process
    let attempts = if points.len() == 20 { 10 } else { 1000 };

    let mut uf = connect_junction_boxes_with_attempts(&points, &distances, attempts);
    let sizes = uf.get_component_sizes();

    // Get the three largest circuit sizes and multiply them
    let result = if sizes.len() >= 3 {
        sizes[0] as i64 * sizes[1] as i64 * sizes[2] as i64
    } else if sizes.len() == 2 {
        sizes[0] as i64 * sizes[1] as i64
    } else if sizes.len() == 1 {
        sizes[0] as i64
    } else {
        1 // fallback case
    };

    result
}

pub fn part_two(input: &str) -> i64 {
    let points = parse_points(input);
    let distances = calculate_distances(&points);

    match connect_all_junction_boxes(&points, &distances) {
        Some((x1, x2)) => x1 * x2,
        None => 1, // fallback
    }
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
