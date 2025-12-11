use std::collections::HashMap;

// Type alias for memoization cache: Map<StartNodeID, PathCount>
// When called from the segmented approach, the "target" node is implicit for that segment.
type PathMemo = HashMap<usize, i64>;

pub fn part_one(input: &str) -> i64 {
    let (graph, name_to_id) = parse_graph(input);

    let start_node = match name_to_id.get("you") {
        Some(&id) => id,
        None => return 0,
    };
    let end_node = match name_to_id.get("out") {
        Some(&id) => id,
        None => return 0,
    };

    // Replace DFS with memoized version for speed.
    let mut memo = PathMemo::new();
    count_paths_memo(&graph, start_node, end_node, &mut memo)
}

pub fn part_two(input: &str) -> i64 {
    let (graph, name_to_id) = parse_graph(input);

    let start_node = match name_to_id.get("svr") {
        Some(&id) => id,
        None => return 0,
    };
    let end_node = match name_to_id.get("out") {
        Some(&id) => id,
        None => return 0,
    };

    let req1 = name_to_id.get("dac").copied();
    let req2 = name_to_id.get("fft").copied();

    if req1.is_none() || req2.is_none() {
        return 0;
    }
    let req1 = req1.unwrap();
    let req2 = req2.unwrap();

    // The logic is based on the input structure being three segments (A, B, C)
    // where the nodes must be visited in one of two orders: A->B->C or A->C->B.
    
    // --- Route A: Start -> Req1 -> Req2 -> End ---

    // Segment 1: Start -> Req1
    let mut memo_s_r1 = PathMemo::new();
    let s_to_r1 = count_paths_memo(&graph, start_node, req1, &mut memo_s_r1);
    
    // Segment 2: Req1 -> Req2
    let mut memo_r1_r2 = PathMemo::new();
    let r1_to_r2 = count_paths_memo(&graph, req1, req2, &mut memo_r1_r2);
    
    // Segment 3: Req2 -> End
    let mut memo_r2_e = PathMemo::new();
    let r2_to_end = count_paths_memo(&graph, req2, end_node, &mut memo_r2_e);

    let route_a = s_to_r1 * r1_to_r2 * r2_to_end;

    // --- Route B: Start -> Req2 -> Req1 -> End ---

    // Segment 1: Start -> Req2
    let mut memo_s_r2 = PathMemo::new();
    let s_to_r2 = count_paths_memo(&graph, start_node, req2, &mut memo_s_r2);
    
    // Segment 2: Req2 -> Req1
    let mut memo_r2_r1 = PathMemo::new();
    let r2_to_r1 = count_paths_memo(&graph, req2, req1, &mut memo_r2_r1);
    
    // Segment 3: Req1 -> End
    let mut memo_r1_e = PathMemo::new();
    let r1_to_end = count_paths_memo(&graph, req1, end_node, &mut memo_r1_e);

    let route_b = s_to_r2 * r2_to_r1 * r1_to_end;

    route_a + route_b
}

// Optimized DFS with Memoization (Dynamic Programming)
// O(V + E) complexity for finding all paths in a DAG.
fn count_paths_memo(
    graph: &[Vec<usize>],
    u: usize,
    target: usize,
    memo: &mut PathMemo
) -> i64 {
    if u == target {
        return 1;
    }

    // Check the cache first
    if let Some(&count) = memo.get(&u) {
        return count;
    }

    let mut count = 0;
    // Iterate over neighbors and sum their path counts
    for &v in &graph[u] {
        count += count_paths_memo(graph, v, target, memo);
    }

    // Cache the result for the current node 'u'
    memo.insert(u, count);
    count
}

fn parse_graph(input: &str) -> (Vec<Vec<usize>>, HashMap<String, usize>) {
    let mut name_to_id: HashMap<String, usize> = HashMap::new();
    let mut next_id = 0;
    
    let mut raw_edges: Vec<(usize, Vec<String>)> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() != 2 { continue; }

        let u_name = parts[0].trim();
        
        // Get or create ID for source
        let u_id = if let Some(&id) = name_to_id.get(u_name) {
            id
        } else {
            let id = next_id;
            name_to_id.insert(u_name.to_string(), id);
            next_id += 1;
            id
        };

        let connections: Vec<String> = parts[1].trim()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();
            
        raw_edges.push((u_id, connections));
    }

    // Pass 2: Ensure all target nodes have IDs (even if they are leaves)
    for (_, targets) in &raw_edges {
        for t_name in targets {
             if !name_to_id.contains_key(t_name) {
                name_to_id.insert(t_name.clone(), next_id);
                next_id += 1;
             }
        }
    }

    // Pass 3: Build the integer adjacency list
    let mut adj = vec![Vec::new(); next_id];
    for (u_id, targets) in raw_edges {
        for t_name in targets {
            let t_id = name_to_id[&t_name]; 
            adj[u_id].push(t_id);
        }
    }

    (adj, name_to_id)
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