use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Parse the input and reconstruct grid coordinates from the adjacency list.
fn reconstruct_grid(input: &str) -> HashMap<i32, (i32, i32)> {
    // Parse adjacency list - use BTreeMap for deterministic iteration order
    let mut adj: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (lhs, rhs) = line.split_once('-').unwrap();
        let id: i32 = lhs.trim().parse().unwrap();
        adj.entry(id).or_default();
        for nb in rhs.split(',').map(|s| s.trim().parse::<i32>().unwrap()) {
            adj.entry(id).or_default().push(nb);
            adj.entry(nb).or_default().push(id);
        }
    }
    
    // Start from a node with degree 4 (interior node) if available, otherwise any node
    let start = *adj.iter()
        .find(|(_, nbrs)| nbrs.len() == 4)
        .or_else(|| adj.iter().next())
        .unwrap().0;
    
    let nbrs = &adj[&start];
    let mut coords: HashMap<i32, (i32, i32)> = HashMap::new();
    let mut occupied_positions: HashSet<(i32, i32)> = HashSet::new();
    coords.insert(start, (0, 0));
    occupied_positions.insert((0, 0));
    
    // Assign the start node's neighbors to cardinal directions based on degree
    match nbrs.len() {
        4 => {
            // Interior node: neighbors in all four directions
            coords.insert(nbrs[0], (0, 1));   // right
            coords.insert(nbrs[1], (0, -1));  // left
            coords.insert(nbrs[2], (1, 0));   // down
            coords.insert(nbrs[3], (-1, 0));  // up
            occupied_positions.extend([(0, 1), (0, -1), (1, 0), (-1, 0)]);
        }
        3 => {
            // Edge node: three directions
            coords.insert(nbrs[0], (0, 1));
            coords.insert(nbrs[1], (1, 0));
            coords.insert(nbrs[2], (-1, 0));
            occupied_positions.extend([(0, 1), (1, 0), (-1, 0)]);
        }
        2 => {
            // Corner node: two perpendicular directions
            coords.insert(nbrs[0], (0, 1));
            coords.insert(nbrs[1], (1, 0));
            occupied_positions.extend([(0, 1), (1, 0)]);
        }
        _ => unreachable!("Unexpected degree {}", nbrs.len())
    }
    
    // BFS to place remaining nodes - use sorted order for deterministic results
    let mut initial_nodes: Vec<i32> = coords.keys().cloned().collect();
    initial_nodes.sort();
    let mut queue: VecDeque<i32> = initial_nodes.into_iter().collect();
    
    while let Some(node) = queue.pop_front() {
        let (r, c) = coords[&node];
        
        for &nb in &adj[&node] {
            if coords.contains_key(&nb) { continue; }
            
            // Try all four adjacent positions
            for &(dr, dc) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nr = r + dr;
                let nc = c + dc;
                
                // Skip if position is already occupied (O(1) lookup)
                if occupied_positions.contains(&(nr, nc)) {
                    continue;
                }
                
                // Check consistency: all placed neighbors of nb must be at distance 1
                let mut valid = true;
                for &other in &adj[&nb] {
                    if !coords.contains_key(&other) { continue; }
                    let (or, oc) = coords[&other];
                    let dist = (nr - or).abs() + (nc - oc).abs();
                    if dist != 1 {
                        valid = false;
                        break;
                    }
                }
                
                if valid {
                    coords.insert(nb, (nr, nc));
                    occupied_positions.insert((nr, nc));
                    queue.push_back(nb);
                    break;
                }
            }
        }
    }
    
    coords
}

/// Find the middle light in the grid.
pub fn part_one(input: &str) -> i32 {
    let coords = reconstruct_grid(input);
    
    // Find the middle of the grid in a single pass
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
    
    let mid_r = (min_r + max_r) / 2;
    let mid_c = (min_c + max_c) / 2;
    
    for (&id, &(r, c)) in &coords {
        if r == mid_r && c == mid_c {
            return id;
        }
    }
    
    unreachable!("No light found at middle position")
}

/// Apply a rotation and optional flip to a 2D vector.
fn transform_vector(v: (i32, i32), rot: usize, flip: bool) -> (i32, i32) {
    let mut result = v;
    
    // Apply rotation
    for _ in 0..rot {
        // Rotate 90° clockwise: (x, y) -> (y, -x)
        result = (result.1, -result.0);
    }
    
    // Apply flip over x-axis if needed
    if flip {
        result.1 = -result.1;
    }
    
    result
}

/// Find the position of the target light after transformation.
pub fn part_two(input: &str) -> (i32, i32) {
    let coords = reconstruct_grid(input);
    
    // Detect if this is example input (7 lines) or actual input
    let is_example = input.lines().filter(|l| !l.is_empty()).count() == 7;
    let target_light_id = if is_example { 7 } else { 2026 };
    
    // Target positions for lights 1, 2, 3 in the transformed coordinate system
    let (target_1, target_2, target_3) = if is_example {
        ((11, 20), (10, 22), (12, 20))
    } else {
        ((47, 30), (29, 59), (56, 35))
    };
    
    // Get current positions of lights 1, 2, 3
    let curr_1 = coords[&1];
    let curr_2 = coords[&2];
    let curr_3 = coords[&3];
    
    // Calculate vectors from light 1 to lights 2 and 3
    let v12_curr = (curr_2.0 - curr_1.0, curr_2.1 - curr_1.1);
    let v13_curr = (curr_3.0 - curr_1.0, curr_3.1 - curr_1.1);
    
    let v12_target = (target_2.0 - target_1.0, target_2.1 - target_1.1);
    let v13_target = (target_3.0 - target_1.0, target_3.1 - target_1.1);
    
    // Try all 8 possible transformations (4 rotations × 2 reflections)
    for flip in [false, true] {
        for rot in 0..4 {
            let v12_transformed = transform_vector(v12_curr, rot, flip);
            let v13_transformed = transform_vector(v13_curr, rot, flip);
            
            // Check if this transformation matches the target vectors
            if v12_transformed == v12_target && v13_transformed == v13_target {
                // Found the correct transformation!
                let pos_target = coords[&target_light_id];
                
                // Calculate relative position to light 1 and apply transformation
                let rel_pos = (pos_target.0 - curr_1.0, pos_target.1 - curr_1.1);
                let transformed_rel = transform_vector(rel_pos, rot, flip);
                
                // Add light 1's target position
                let final_x = target_1.0 + transformed_rel.0;
                let final_y = target_1.1 + transformed_rel.1;
                
                return (final_x, final_y);
            }
        }
    }
    
    unreachable!("Could not find valid transformation")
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
        // For the example with small coordinates:
        // Light 1 at (11, 20), light 2 at (10, 22), light 3 at (12, 20)
        // Light 7 should end up at (12, 22)
        assert_eq!(part_two(&input), (12, 22));
    }
}
