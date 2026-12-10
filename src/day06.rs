use rustc_hash::{FxBuildHasher, FxHashMap};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::collections::hash_map::Entry;

/// A parsed adjacency list. Neighbors are stored in a `BTreeSet` so that
/// duplicate edges (listed from both ends) collapse and iteration is ordered.
type Adjacency = BTreeMap<i32, BTreeSet<i32>>;

/// Parse the input into an adjacency list. Blank lines (including CRLF-only
/// leftovers) are skipped via `trim()`.
fn parse_adjacency(input: &str) -> Adjacency {
    let mut adj: Adjacency = BTreeMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (lhs, rhs) = line
            .split_once('-')
            .expect("line without '-' separator");
        // `line` is already trimmed, so `lhs` needs no further trimming.
        let id: i32 = lhs.parse().expect("invalid node id");
        adj.entry(id).or_default();
        for nb in rhs.split(',').map(|s| s.trim()) {
            let nb: i32 = nb.parse().expect("invalid neighbor id");
            adj.entry(id).or_default().insert(nb);
            adj.entry(nb).or_default().insert(id);
        }
    }
    adj
}

/// Breadth-first search returning the graph distance from `src` to every node.
fn bfs(adj: &Adjacency, src: i32) -> FxHashMap<i32, i32> {
    let mut dist = FxHashMap::default();
    dist.insert(src, 0);
    let mut queue = VecDeque::from([src]);
    while let Some(u) = queue.pop_front() {
        let du = dist[&u];
        for &v in &adj[&u] {
            if let Entry::Vacant(e) = dist.entry(v) {
                e.insert(du + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

/// Reconstruct grid coordinates `(row, col)` for every light from the adjacency
/// list.
///
/// This assumes the graph is a single connected component shaped as a full
/// rectangular grid of at least 2x2 (a 1xN strip has degree-1 endpoints, so it
/// has no four corners and is rejected by the assertion below). It uses the
/// deterministic corner-distance method rather than greedy placement:
///
/// 1. The four degree-2 nodes are the corners of the rectangle.
/// 2. Pick a corner `A`; BFS from it gives `dA = row + col` for every node.
/// 3. Pick an *adjacent* corner `B` (the nearest corner to `A`, i.e. one along a
///    side rather than the diagonal). With `A = (0, 0)` and `B = (0, w)`, BFS
///    from `B` gives `dB = row + (w - col)`, where `w = dA[B]` is the number of
///    columns minus one. Solving the two equations yields:
///    `col = (dA - dB + w) / 2`
///    `row = (dA + dB - w) / 2`
///
/// For a valid full grid both numerators are non-negative and even, so we
/// assert that parity rather than flooring (which would silently hide errors).
/// This is order-independent, needs no backtracking, and runs in O(V + E).
fn reconstruct_grid(input: &str) -> FxHashMap<i32, (i32, i32)> {
    let adj = parse_adjacency(input);

    // Corners are the degree-2 nodes.
    let corners: Vec<i32> = adj
        .iter()
        .filter(|(_, nbrs)| nbrs.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    assert!(
        corners.len() == 4,
        "expected a rectangular grid with 4 corners, found {}",
        corners.len()
    );

    // Corner A and its BFS distances.
    let a = corners[0];
    let da = bfs(&adj, a);

    // Reject disconnected graphs up front so later indexing fails with a clear
    // message instead of a bare index-out-of-bounds panic.
    assert_eq!(
        da.len(),
        adj.len(),
        "graph is not connected: reached {} of {} nodes",
        da.len(),
        adj.len()
    );

    // Corner B: the corner nearest to A (an adjacent corner along a side).
    let b = *corners
        .iter()
        .filter(|&&c| c != a)
        .min_by_key(|&&c| da[&c])
        .expect("no other corner");
    let db = bfs(&adj, b);
    let w = da[&b]; // columns minus one

    let mut coords = FxHashMap::with_capacity_and_hasher(adj.len(), FxBuildHasher);
    for &id in adj.keys() {
        let num_col = da[&id] - db[&id] + w;
        let num_row = da[&id] + db[&id] - w;
        // In a valid full grid both numerators are non-negative and even. A
        // parity failure means the graph is not a full rectangle.
        assert!(
            num_col >= 0 && num_row >= 0 && num_col % 2 == 0 && num_row % 2 == 0,
            "node {} does not lie on a full grid (num_col={}, num_row={})",
            id, num_col, num_row
        );
        coords.insert(id, (num_row / 2, num_col / 2));
    }

    // Sanity check: no two lights share a grid cell. This is O(V log V) and
    // only ~4% of reconstruct time, so it runs in debug/test builds but is
    // compiled out of release. The unconditional parity/non-negative assert in
    // the loop above already catches the realistic breakage classes.
    debug_assert!(
        coords.values().collect::<BTreeSet<_>>().len() == coords.len(),
        "reconstructed coordinates collide"
    );

    coords
}

/// Find the id of the light at the middle of the grid.
pub fn part_one(input: &str) -> i32 {
    let coords = reconstruct_grid(input);

    // Grid bounds in a single pass.
    let mut min_r = i32::MAX;
    let mut max_r = i32::MIN;
    let mut min_c = i32::MAX;
    let mut max_c = i32::MIN;
    for &(r, c) in coords.values() {
        min_r = min_r.min(r);
        max_r = max_r.max(r);
        min_c = min_c.min(c);
        max_c = max_c.max(c);
    }

    // An even-sized dimension has two "middle" cells, making the answer depend
    // on the arbitrary reconstruction orientation. The puzzle guarantees odd
    // sizes; assert it so a violation fails loudly instead of silently.
    assert!(
        (max_r - min_r) % 2 == 0 && (max_c - min_c) % 2 == 0,
        "grid dimensions must be odd for a unique middle cell"
    );

    let mid_r = (min_r + max_r) / 2;
    let mid_c = (min_c + max_c) / 2;

    coords
        .iter()
        .find(|(_, &(r, c))| r == mid_r && c == mid_c)
        .map(|(&id, _)| id)
        .expect("no light at the middle position")
}

/// The configuration for [`part_two_with`]: which light to locate and the
/// target positions of lights 1, 2, 3 in the transformed coordinate system.
struct PartTwoConfig {
    /// The light whose final position we want (e.g. 2026, or 7 for the example).
    target_light: i32,
    /// Target positions of lights 1, 2, 3 as `(row, col)`.
    targets: [(i32, i32); 3],
}

/// Apply `rot` 90° clockwise rotations then an optional flip to a `(row, col)`
/// vector. Note the components are `(row, col)`, not `(x, y)`; this is harmless
/// because all eight symmetries are tried in [`part_two_with`].
fn transform_vector(v: (i32, i32), rot: u32, flip: bool) -> (i32, i32) {
    let mut result = v;
    for _ in 0..rot {
        // Rotate 90° clockwise: (row, col) -> (col, -row)
        result = (result.1, -result.0);
    }
    if flip {
        result.1 = -result.1;
    }
    result
}

/// Locate `config.target_light` after applying the unique rigid transformation
/// (rotation + optional reflection) that maps lights 1, 2, 3 onto their targets.
fn part_two_with(input: &str, config: &PartTwoConfig) -> (i32, i32) {
    let coords = reconstruct_grid(input);

    let curr_1 = *coords.get(&1).expect("light 1 missing");
    let curr_2 = *coords.get(&2).expect("light 2 missing");
    let curr_3 = *coords.get(&3).expect("light 3 missing");
    let pos_target = *coords
        .get(&config.target_light)
        .unwrap_or_else(|| panic!("light {} missing", config.target_light));

    // Vectors from light 1 to lights 2 and 3, in both coordinate systems.
    let v12_curr = (curr_2.0 - curr_1.0, curr_2.1 - curr_1.1);
    let v13_curr = (curr_3.0 - curr_1.0, curr_3.1 - curr_1.1);
    let (t1, t2, t3) = (config.targets[0], config.targets[1], config.targets[2]);
    let v12_target = (t2.0 - t1.0, t2.1 - t1.1);
    let v13_target = (t3.0 - t1.0, t3.1 - t1.1);

    // Guard against collinear reference lights: if the cross product is zero the
    // two vectors do not uniquely determine the transformation.
    let cross = v12_curr.0 * v13_curr.1 - v12_curr.1 * v13_curr.0;
    assert!(cross != 0, "lights 1, 2, 3 are collinear; transform is ambiguous");

    // Try all eight symmetries and require exactly one match.
    let mut matches = Vec::new();
    for flip in [false, true] {
        for rot in 0..4 {
            if transform_vector(v12_curr, rot, flip) == v12_target
                && transform_vector(v13_curr, rot, flip) == v13_target
            {
                matches.push((rot, flip));
            }
        }
    }
    // With non-collinear lights exactly one of the eight symmetries can map the
    // reference vectors onto their targets. Assert that here so the code matches
    // its intent and any ambiguity fails loudly.
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one matching symmetry, found {}",
        matches.len()
    );
    let (rot, flip) = matches[0];

    // Apply that symmetry to the target light's offset from light 1.
    let rel = (pos_target.0 - curr_1.0, pos_target.1 - curr_1.1);
    let transformed = transform_vector(rel, rot, flip);
    (t1.0 + transformed.0, t1.1 + transformed.1)
}

/// Solve part two for the puzzle's actual input.
pub fn part_two(input: &str) -> (i32, i32) {
    let config = PartTwoConfig {
        target_light: 2026,
        targets: [(47, 30), (29, 59), (56, 35)],
    };
    part_two_with(input, &config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input = read_example(6, 1);
        assert_eq!(part_one(&input), 6);
    }

    #[test]
    fn example_part_two() {
        let input = read_example(6, 2);
        let config = PartTwoConfig {
            target_light: 7,
            targets: [(11, 20), (10, 22), (12, 20)],
        };
        assert_eq!(part_two_with(&input, &config), (12, 22));
    }
}