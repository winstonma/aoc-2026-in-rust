use itertools::Itertools;
use std::collections::HashMap;

/// Type alias for memoization cache: Map<NodeId, PathCount>
/// When called from the segmented approach, the "target" node is implicit for that segment.
type PathMemo = HashMap<usize, i64>;

/// Count all paths from current_node to target_node in a directed acyclic graph using memoization.
/// This is a dynamic programming approach with O(V + E) complexity for DAGs.
///
/// # Arguments
/// * `graph` - Adjacency list representation of the graph where graph[i] contains neighbors of node i
/// * `current_node` - Starting node for path counting
/// * `target_node` - Destination node for path counting
/// * `memo` - Memoization cache to store previously computed results
///
/// # Returns
/// Number of unique paths from current_node to target_node
fn count_paths_memo(
    graph: &[Vec<usize>],
    current_node: usize,
    target_node: usize,
    memo: &mut PathMemo,
) -> i64 {
    if current_node == target_node {
        return 1;
    }

    // Check the cache first to avoid recomputation
    if let Some(&count) = memo.get(&current_node) {
        return count;
    }

    let mut path_count = 0;
    // Iterate over neighbors and sum their path counts using recursion with memoization
    for &neighbor in &graph[current_node] {
        path_count += count_paths_memo(graph, neighbor, target_node, memo);
    }

    // Cache the computed result for the current node to avoid redundant calculations
    memo.insert(current_node, path_count);
    path_count
}

/// Parse the input string into a graph represented as an adjacency list and node name mapping.
///
/// Input format: "node1: neighbor1 neighbor2\nnode2: neighbor3 neighbor4"
///
/// # Arguments
/// * `input` - String slice containing the graph representation
///
/// # Returns
/// Tuple containing (adjacency_list, node_name_to_id_map)
fn parse_graph(input: &str) -> (Vec<Vec<usize>>, HashMap<String, usize>) {
    let mut node_name_to_id: HashMap<String, usize> = HashMap::new();
    let mut next_id = 0;

    let mut raw_edges: Vec<(usize, Vec<String>)> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() != 2 {
            continue;
        }

        let source_node_name = parts[0].trim();

        // Get or create unique ID for the source node
        let source_node_id =
            if let Some(&id) = node_name_to_id.get(source_node_name) {
                id
            } else {
                let id = next_id;
                node_name_to_id.insert(source_node_name.to_string(), id);
                next_id += 1;
                id
            };

        let connected_nodes: Vec<String> = parts[1]
            .trim()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        raw_edges.push((source_node_id, connected_nodes));
    }

    // Pass 2: Ensure all target nodes have IDs assigned (even if they are leaf nodes)
    for (_, targets) in &raw_edges {
        for target_node_name in targets {
            if !node_name_to_id.contains_key(target_node_name) {
                node_name_to_id.insert(target_node_name.clone(), next_id);
                next_id += 1;
            }
        }
    }

    // Pass 3: Build the integer adjacency list based on node IDs
    let mut adjacency_list = vec![Vec::new(); next_id];
    for (source_node_id, targets) in raw_edges {
        for target_node_name in targets {
            let target_node_id = node_name_to_id[&target_node_name];
            adjacency_list[source_node_id].push(target_node_id);
        }
    }

    (adjacency_list, node_name_to_id)
}

/// Calculate the total number of paths for a sequence of nodes by multiplying
/// the path counts between consecutive nodes in the sequence.
///
/// For a sequence [A, B, C, D], this calculates paths(A->B) * paths(B->C) * paths(C->D)
///
/// # Arguments
/// * `graph` - The adjacency list representation of the graph
/// * `nodes` - Slice of node IDs representing the sequence of nodes to visit
///
/// # Returns
/// Total number of paths for the entire sequence
fn calculate_path_sequence(graph: &[Vec<usize>], nodes: &[usize]) -> i64 {
    if nodes.len() < 2 {
        return 1; // Single node or empty sequence has one "path" (no movement required)
    }

    let mut total_paths = 1;
    // Process each consecutive pair of nodes using itertools::tuple_windows
    for (start, end) in nodes.iter().tuple_windows() {
        // Use a fresh memoization cache for each segment to prevent interference between calculations
        let mut memo = PathMemo::new();
        let paths = count_paths_memo(graph, *start, *end, &mut memo);
        total_paths *= paths;
    }

    total_paths
}

/// Solve Part 1: Count the number of paths from "you" to "out" in the graph.
///
/// # Arguments
/// * `input` - String slice containing the graph representation
///
/// # Returns
/// Number of unique paths from "you" to "out"
pub fn part_one(input: &str) -> i64 {
    let (graph, node_name_to_id) = parse_graph(input);

    let start_node_id = match node_name_to_id.get("you") {
        Some(&id) => id,
        None => return 0, // Keeping this for compatibility with existing tests
    };
    let end_node_id = match node_name_to_id.get("out") {
        Some(&id) => id,
        None => return 0, // Keeping this for compatibility with existing tests
    };

    // Use memoized DFS to efficiently count all paths
    let mut memo = PathMemo::new();
    count_paths_memo(&graph, start_node_id, end_node_id, &mut memo)
}

/// Solve Part 2: Count the number of paths from "svr" to "out" that visit both "dac" and "fft",
/// considering both possible orders: svr -> dac -> fft -> out OR svr -> fft -> dac -> out.
///
/// # Arguments
/// * `input` - String slice containing the graph representation
///
/// # Returns
/// Sum of path counts for both possible routes through the required nodes
pub fn part_two(input: &str) -> i64 {
    let (graph, node_name_to_id) = parse_graph(input);

    let start_node_id = match node_name_to_id.get("svr") {
        Some(&id) => id,
        None => return 0, // Keeping this for compatibility with existing tests
    };
    let end_node_id = match node_name_to_id.get("out") {
        Some(&id) => id,
        None => return 0, // Keeping this for compatibility with existing tests
    };

    let required_node1_id = node_name_to_id.get("dac").copied();
    let required_node2_id = node_name_to_id.get("fft").copied();

    if required_node1_id.is_none() || required_node2_id.is_none() {
        return 0; // Keeping this for compatibility with existing tests
    }
    let required_node1_id = required_node1_id.unwrap();
    let required_node2_id = required_node2_id.unwrap();

    // The problem involves visiting required nodes in either order:
    // Route A: Start -> RequiredNode1 -> RequiredNode2 -> End
    // Route B: Start -> RequiredNode2 -> RequiredNode1 -> End

    // Calculate paths for both possible sequences
    let route_a_paths = calculate_path_sequence(
        &graph,
        &[
            start_node_id,
            required_node1_id,
            required_node2_id,
            end_node_id,
        ],
    );

    let route_b_paths = calculate_path_sequence(
        &graph,
        &[
            start_node_id,
            required_node2_id,
            required_node1_id,
            end_node_id,
        ],
    );

    route_a_paths + route_b_paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(11, 1);
        assert_eq!(part_one(&input1), 5);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(11, 2);
        assert_eq!(part_two(&input2), 2);
    }
}
