use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

const LEFT: usize = 0;
const RIGHT: usize = 1;
const TOP: usize = 2;
const BOTTOM: usize = 3;
const INF: u64 = u64::MAX;
type Distances = [[u64; 4]; 4];

struct Room {
    children: Vec<usize>,
    floor: Vec<bool>,
}

struct Workshop {
    rooms: Vec<Room>,
    root: usize,
    size: usize,
    door_x: usize,
    door_y: usize,
}

fn parse(input: &str) -> Workshop {
    let mut lines = input.lines().map(str::trim).peekable();
    let mut raw = Vec::new();
    while lines.peek().is_some() {
        while lines.peek().is_some_and(|line| line.is_empty()) {
            lines.next();
        }
        let Some(header) = lines.next() else { break };
        let name = header
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
            .expect("invalid room header");
        let mut chars = name.chars();
        let name = chars.next().expect("empty room name");
        assert!(chars.next().is_none(), "room name must be one character");

        while lines.peek().is_some_and(|line| line.is_empty()) {
            lines.next();
        }
        let mut recursive = Vec::new();
        while lines.peek().is_some_and(|line| !line.is_empty()) {
            recursive.push(lines.next().unwrap().chars().collect::<Vec<_>>());
        }
        let size = recursive.len();
        assert!(size >= 3, "room grid must be at least 3 by 3");
        assert!(
            recursive.iter().all(|row| row.len() == size),
            "recursive grid must be square"
        );
        while lines.peek().is_some_and(|line| line.is_empty()) {
            lines.next();
        }
        let mut floor = Vec::with_capacity(size * size);
        for _ in 0..size {
            let row = lines.next().expect("missing mundane room row");
            assert_eq!(row.len(), size, "mundane grid must be square");
            for byte in row.bytes() {
                match byte {
                    b'.' => floor.push(true),
                    b'#' => floor.push(false),
                    _ => panic!("invalid mundane room cell"),
                }
            }
        }
        raw.push((name, recursive, floor));
    }

    let mut indices = FxHashMap::default();
    for (index, (name, _, _)) in raw.iter().enumerate() {
        assert!(
            indices.insert(*name, index).is_none(),
            "duplicate room name"
        );
    }
    let root = *indices.get(&'T').expect("missing root room T");
    let size = raw[root].1.len();
    let mut doors = None;
    let mut rooms = Vec::with_capacity(raw.len());
    for (_, children, floor) in raw {
        assert_eq!(children.len(), size, "room sizes differ");
        let openings = [
            (0..size).filter(|&y| floor[y * size]).collect::<Vec<_>>(),
            (0..size)
                .filter(|&y| floor[y * size + size - 1])
                .collect::<Vec<_>>(),
            (0..size).filter(|&x| floor[x]).collect::<Vec<_>>(),
            (0..size)
                .filter(|&x| floor[(size - 1) * size + x])
                .collect::<Vec<_>>(),
        ];
        assert!(
            openings.iter().all(|side| side.len() == 1),
            "each side must have one door"
        );
        let (y, x) = (openings[LEFT][0], openings[TOP][0]);
        assert!(
            x > 0 && x + 1 < size && y > 0 && y + 1 < size,
            "corner doors are unsupported"
        );
        assert!(
            openings[RIGHT][0] == y && openings[BOTTOM][0] == x,
            "opposite doors must align"
        );
        if let Some(expected) = doors {
            assert_eq!(
                (x, y),
                expected,
                "all rooms must use the same door positions"
            );
        } else {
            doors = Some((x, y));
        }
        rooms.push(Room {
            children: children
                .into_iter()
                .flatten()
                .map(|child| {
                    *indices
                        .get(&child)
                        .expect("unknown room name in recursive grid")
                })
                .collect(),
            floor,
        });
    }
    let (door_x, door_y) = doors.expect("missing rooms");
    Workshop {
        rooms,
        root,
        size,
        door_x,
        door_y,
    }
}

fn mundane_distances(workshop: &Workshop, room: &Room) -> Distances {
    let n = workshop.size;
    let doors = [
        workshop.door_y * n,
        workshop.door_y * n + n - 1,
        workshop.door_x,
        (n - 1) * n + workshop.door_x,
    ];
    let mut result = [[INF; 4]; 4];
    for (side, &start) in doors.iter().enumerate() {
        let mut distances = vec![INF; n * n];
        distances[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(cell) = queue.pop_front() {
            let x = cell % n;
            let y = cell / n;
            let neighbors = [
                x.checked_sub(1).map(|x| y * n + x),
                (x + 1 < n).then_some(y * n + x + 1),
                y.checked_sub(1).map(|y| y * n + x),
                (y + 1 < n).then_some((y + 1) * n + x),
            ];
            for next in neighbors.into_iter().flatten() {
                if room.floor[next] && distances[next] == INF {
                    distances[next] = distances[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
        for (other, &cell) in doors.iter().enumerate() {
            result[side][other] = distances[cell];
        }
    }
    result
}

fn node(x: usize, y: usize, side: usize, n: usize) -> usize {
    (y * n + x) * 4 + side
}

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn unite(parent: &mut [usize], a: usize, b: usize) {
    let a = find(parent, a);
    let b = find(parent, b);
    parent[a] = b;
}

fn expanded_distances(
    workshop: &Workshop,
    room: &Room,
    child_distances: &[Distances],
) -> Distances {
    let n = workshop.size;
    let count = n * n * 4;
    let mut parent: Vec<usize> = (0..count).collect();
    for y in 0..n {
        for x in 0..n {
            let distances = &child_distances[room.children[y * n + x]];
            for (a, row) in distances.iter().enumerate() {
                for (b, &distance) in row.iter().enumerate().take(a) {
                    if distance != INF {
                        unite(
                            &mut parent,
                            node(x, y, a, n),
                            node(x, y, b, n),
                        );
                    }
                }
            }
            if x > 0 {
                unite(
                    &mut parent,
                    node(x, y, LEFT, n),
                    node(x - 1, y, RIGHT, n),
                );
            }
            if y > 0 {
                unite(
                    &mut parent,
                    node(x, y, TOP, n),
                    node(x, y - 1, BOTTOM, n),
                );
            }
        }
    }

    let ports = [
        node(0, workshop.door_y, LEFT, n),
        node(n - 1, workshop.door_y, RIGHT, n),
        node(workshop.door_x, 0, TOP, n),
        node(workshop.door_x, n - 1, BOTTOM, n),
    ];
    // Omitted child boundary doors are isolated. Only central doors can
    // connect children, so noncentral parent doors must remain isolated too.
    let mut boundary: FxHashMap<usize, (usize, bool)> = FxHashMap::default();
    for p in 0..n {
        for port in [
            node(0, p, LEFT, n),
            node(n - 1, p, RIGHT, n),
            node(p, 0, TOP, n),
            node(p, n - 1, BOTTOM, n),
        ] {
            let root = find(&mut parent, port);
            let entry = boundary.entry(root).or_insert((0, false));
            entry.0 += 1;
            entry.1 |= !ports.contains(&port);
        }
    }
    assert!(
        boundary.values().all(|&(count, noncentral)| count == 1 || !noncentral),
        "room expansion has connected noncentral boundary doors; four-door reduction is not valid"
    );

    let mut result = [[INF; 4]; 4];
    for (side, &start) in ports.iter().enumerate() {
        let mut distances = vec![INF; count];
        distances[start] = 0;
        let mut queue = BinaryHeap::from([(Reverse(0_u64), start)]);
        while let Some((Reverse(cost), current)) = queue.pop() {
            if cost != distances[current] {
                continue;
            }
            let cell = current / 4;
            let current_side = current % 4;
            let (x, y) = (cell % n, cell / n);
            let matrix = &child_distances[room.children[cell]];
            let neighbor = match current_side {
                LEFT if x > 0 => Some(node(x - 1, y, RIGHT, n)),
                RIGHT if x + 1 < n => Some(node(x + 1, y, LEFT, n)),
                TOP if y > 0 => Some(node(x, y - 1, BOTTOM, n)),
                BOTTOM if y + 1 < n => Some(node(x, y + 1, TOP, n)),
                _ => None,
            };
            for (next, weight) in (0..4)
                .map(|other| (cell * 4 + other, matrix[current_side][other]))
                .chain(neighbor.into_iter().map(|next| (next, 1)))
            {
                if weight == INF {
                    continue;
                }
                let new_cost =
                    cost.checked_add(weight).expect("path length overflow");
                if new_cost < distances[next] {
                    distances[next] = new_cost;
                    queue.push((Reverse(new_cost), next));
                }
            }
        }
        for (other, &port) in ports.iter().enumerate() {
            result[side][other] = distances[port];
        }
    }
    result
}

fn shortest_path(input: &str, expansions: usize) -> u64 {
    let workshop = parse(input);
    // The initial recursive T grid adds one level before the requested expansions.
    let mut reachable =
        vec![vec![false; workshop.rooms.len()]; expansions + 2];
    reachable[0][workshop.root] = true;
    for depth in 0..=expansions {
        for (index, room) in workshop.rooms.iter().enumerate() {
            if reachable[depth][index] {
                for &child in &room.children {
                    reachable[depth + 1][child] = true;
                }
            }
        }
    }
    let mut distances: Vec<_> = workshop
        .rooms
        .iter()
        .map(|room| mundane_distances(&workshop, room))
        .collect();
    for depth in (0..=expansions).rev() {
        distances = workshop
            .rooms
            .iter()
            .enumerate()
            .map(|(index, room)| {
                if reachable[depth][index] {
                    expanded_distances(&workshop, room, &distances)
                } else {
                    [[INF; 4]; 4]
                }
            })
            .collect();
    }
    // The verified invariant makes every other exterior door a dead end.
    let answer = distances[workshop.root][LEFT][RIGHT];
    assert_ne!(answer, INF, "no path from the left edge to the right edge");
    answer
}

/// Find the shortest route after eight recursive expansions.
pub fn part_one(input: &str) -> i64 {
    i64::try_from(shortest_path(input, 8)).expect("path length exceeds i64")
}

// Part two has not been implemented.
pub fn part_two(_input: &str) -> i64 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;


    #[test]
    fn example_part_one() {
        let input = read_example(12, 1);
        assert_eq!(shortest_path(&input, 0), 40);
        assert_eq!(part_one(&input), 19_472_200);
    }


    #[test]
    #[ignore = "part two is not implemented"]
    fn example_part_two() {
        let input = read_example(12, 2);
        assert_eq!(part_two(&input), 1);
    }
}
