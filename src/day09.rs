type Position = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    const fn bit(self) -> u8 {
        1 << self as u8
    }

    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn neighbor(
        self,
        (r, c): Position,
        rows: usize,
        cols: usize,
    ) -> Option<Position> {
        let (dr, dc) = match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        };
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (nr < rows && nc < cols).then_some((nr, nc))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    F,     // connects down and right
    Seven, // connects down and left
    L,     // connects up and right
    J,     // connects up and left
}

fn parse_tile(c: char) -> Tile {
    match c {
        '#' => Tile::Obstruction,
        '.' => Tile::Damaged,
        '|' => Tile::Vertical,
        '-' => Tile::Horizontal,
        'F' => Tile::F,
        '7' => Tile::Seven,
        'L' => Tile::L,
        'J' => Tile::J,
        _ => panic!("unexpected char"),
    }
}

fn parse_grid(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| line.chars().map(parse_tile).collect())
        .collect()
}

impl Tile {
    const SHAPES: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::F,
        Self::Seven,
        Self::L,
        Self::J,
    ];

    fn connections(self) -> u8 {
        use Direction::{Down, Left, Right, Up};
        match self {
            Self::Obstruction | Self::Damaged => 0,
            Self::Vertical => Up.bit() | Down.bit(),
            Self::Horizontal => Left.bit() | Right.bit(),
            Self::F => Down.bit() | Right.bit(),
            Self::Seven => Down.bit() | Left.bit(),
            Self::L => Up.bit() | Right.bit(),
            Self::J => Up.bit() | Left.bit(),
        }
    }

    fn connects(self, direction: Direction) -> bool {
        self.connections() & direction.bit() != 0
    }
}

fn base_time(t: Tile) -> i64 {
    match t {
        Tile::Vertical => 2,
        Tile::Horizontal => 3,
        Tile::F => 5,
        Tile::Seven => 7,
        Tile::L => 11,
        Tile::J => 13,
        _ => 0,
    }
}

/// Get all valid shapes for a damaged tile given the current grid state.
fn get_valid_shapes(
    r: usize,
    c: usize,
    grid: &[Vec<Tile>],
    rows: usize,
    cols: usize,
) -> impl DoubleEndedIterator<Item = Tile> {
    let mut required = 0;
    let mut forbidden = 0;
    for direction in Direction::ALL {
        match direction.neighbor((r, c), rows, cols) {
            Some((nr, nc)) if grid[nr][nc] == Tile::Damaged => {}
            Some((nr, nc)) if grid[nr][nc].connects(direction.opposite()) => {
                required |= direction.bit();
            }
            _ => forbidden |= direction.bit(),
        }
    }

    Tile::SHAPES.into_iter().filter(move |shape| {
        let connections = shape.connections();
        connections & required == required && connections & forbidden == 0
    })
}

/// Part 1: Iteratively deduce shapes using local constraints only.
fn deduce_part1(grid: &mut [Vec<Tile>]) {
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let mut changed = false;
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == Tile::Damaged {
                    let mut valid = get_valid_shapes(r, c, grid, rows, cols);
                    if let (Some(shape), None) = (valid.next(), valid.next())
                    {
                        grid[r][c] = shape;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn propagate_constraints(
    grid: &mut [Vec<Tile>],
    trail: &mut Vec<Position>,
    from: usize,
) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut index = from;

    while index < trail.len() {
        let (r, c) = trail[index];
        index += 1;
        for direction in Direction::ALL {
            let Some((nr, nc)) = direction.neighbor((r, c), rows, cols)
            else {
                continue;
            };
            if grid[nr][nc] != Tile::Damaged {
                continue;
            }

            let mut valid = get_valid_shapes(nr, nc, grid, rows, cols);
            match (valid.next(), valid.next()) {
                (None, _) => return false,
                (Some(shape), None) => {
                    grid[nr][nc] = shape;
                    trail.push((nr, nc));
                }
                _ => {}
            }
        }
    }

    true
}

struct ConnectivityScratch {
    // The zero-masked border lets flood-fill neighbors use fixed offsets.
    width: usize,
    masks: Vec<u8>,
    seen: Vec<u32>,
    epoch: u32,
    pending: Vec<usize>,
}

impl ConnectivityScratch {
    fn new(grid: &[Vec<Tile>]) -> Self {
        debug_assert!(Direction::ALL.iter().enumerate().all(
            |(index, &dir)| {
                dir as usize == index
                    && dir.opposite() as usize == (index ^ 1)
            }
        ));
        let width = grid[0].len() + 2;
        let size = (grid.len() + 2) * width;
        let mut scratch = Self {
            width,
            masks: vec![0; size],
            seen: vec![0; size],
            epoch: 0,
            pending: Vec::new(),
        };
        for (r, row) in grid.iter().enumerate() {
            for (c, &tile) in row.iter().take(width - 2).enumerate() {
                scratch.set_tile((r, c), tile);
            }
        }
        scratch
    }

    fn index(&self, (r, c): Position) -> usize {
        (r + 1) * self.width + c + 1
    }

    fn set_tile(&mut self, pos: Position, tile: Tile) {
        let index = self.index(pos);
        self.masks[index] = if tile == Tile::Damaged {
            0b1111
        } else {
            tile.connections()
        };
    }
}

fn remaining_connected(
    visited: &[bool],
    visited_count: usize,
    current: Position,
    start: Position,
    total: usize,
    scratch: &mut ConnectivityScratch,
) -> bool {
    if scratch.epoch == u32::MAX {
        scratch.seen.fill(0);
        scratch.epoch = 1;
    } else {
        scratch.epoch += 1;
    }
    let epoch = scratch.epoch;
    let current = scratch.index(current);
    let start = scratch.index(start);
    scratch.pending.clear();
    scratch.pending.push(current);
    scratch.seen[current] = epoch;
    let mut reached = 0;

    while let Some(index) = scratch.pending.pop() {
        reached += 1;
        // The start is the endpoint, not a bridge between remaining regions.
        if index == start {
            continue;
        }

        let neighbors = [
            index - scratch.width,
            index + scratch.width,
            index - 1,
            index + 1,
        ];
        let mask = scratch.masks[index];
        for (direction, next) in neighbors.into_iter().enumerate() {
            if mask & (1 << direction) == 0
                || scratch.seen[next] == epoch
                || (next != start && visited[next])
                || scratch.masks[next] & (1 << (direction ^ 1)) == 0
            {
                continue;
            }
            scratch.seen[next] = epoch;
            scratch.pending.push(next);
        }
    }

    // The current tile and start are counted in both visited and reached.
    reached == total - visited_count + 2
}

/// Part 2: Fill remaining damaged tiles to form a single closed loop using DFS.
fn solve_loop(grid: &mut [Vec<Tile>]) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut colors = [0usize; 2];
    for (r, row) in grid.iter().enumerate() {
        for (c, tile) in row[..cols].iter().enumerate() {
            if *tile != Tile::Obstruction {
                colors[(r + c) % 2] += 1;
            }
        }
    }
    if colors[0] != colors[1] {
        return false;
    }
    let total = colors[0] + colors[1];

    // Find start: first known trace tile
    let start = (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))).find(
        |&(r, c)| {
            grid[r][c] != Tile::Obstruction && grid[r][c] != Tile::Damaged
        },
    );

    let Some(start) = start else { return false };

    // Get neighbors of a known tile (positions it connects to)
    fn get_neighbors(
        pos: Position,
        grid: &[Vec<Tile>],
        rows: usize,
        cols: usize,
    ) -> [Option<Position>; 2] {
        let tile = grid[pos.0][pos.1];
        let mut neighbors = [None; 2];
        let mut count = 0;
        for direction in Direction::ALL {
            if tile.connects(direction) {
                if let Some(next) = direction.neighbor(pos, rows, cols) {
                    neighbors[count] = Some(next);
                    count += 1;
                }
            }
        }
        neighbors
    }

    fn close_loop(
        pos: Position,
        prev: Position,
        start: Position,
        grid: &mut [Vec<Tile>],
    ) -> bool {
        let rows = grid.len();
        let cols = grid[0].len();
        if prev == start
            || !get_neighbors(start, grid, rows, cols).contains(&Some(pos))
        {
            return false;
        }

        let (r, c) = pos;
        if grid[r][c] == Tile::Damaged {
            for shape in get_valid_shapes(r, c, grid, rows, cols) {
                grid[r][c] = shape;
                let neighbors = get_neighbors(pos, grid, rows, cols);
                if neighbors.contains(&Some(prev))
                    && neighbors.contains(&Some(start))
                {
                    return true;
                }
            }
            grid[r][c] = Tile::Damaged;
            false
        } else {
            let neighbors = get_neighbors(pos, grid, rows, cols);
            neighbors.contains(&Some(prev))
                && neighbors.contains(&Some(start))
        }
    }

    fn undo_assignments(
        grid: &mut [Vec<Tile>],
        trail: &mut Vec<Position>,
        mark: usize,
        scratch: &mut ConnectivityScratch,
    ) {
        while trail.len() > mark {
            let pos @ (r, c) =
                trail.pop().expect("trail length exceeds mark");
            grid[r][c] = Tile::Damaged;
            scratch.set_tile(pos, Tile::Damaged);
        }
    }

    fn dfs(
        first: Position,
        grid: &mut [Vec<Tile>],
        start: Position,
        total: usize,
    ) -> bool {
        enum Step {
            Visit {
                pos: Position,
                prev: Position,
            },
            Try {
                pos: Position,
                next: Position,
                shape: Option<Tile>,
            },
            Undo {
                next: Position,
                mark: usize,
            },
        }

        let rows = grid.len();
        let cols = grid[0].len();
        let mut visited_count = 2;
        let mut trail = Vec::new();
        let mut scratch = ConnectivityScratch::new(grid);
        let mut visited = vec![false; scratch.masks.len()];
        visited[scratch.index(start)] = true;
        visited[scratch.index(first)] = true;
        let mut steps = vec![Step::Visit {
            pos: first,
            prev: start,
        }];
        while let Some(step) = steps.pop() {
            match step {
                Step::Visit { pos, prev } => {
                    let (r, c) = pos;
                    if visited_count == total {
                        if close_loop(pos, prev, start, grid) {
                            return true;
                        }
                        continue;
                    }

                    if grid[r][c] != Tile::Damaged {
                        let neighbors = get_neighbors(pos, grid, rows, cols);
                        if neighbors.contains(&Some(prev)) {
                            for next in neighbors.into_iter().flatten().rev()
                            {
                                if next != prev
                                    && grid[next.0][next.1]
                                        != Tile::Obstruction
                                {
                                    steps.push(Step::Try {
                                        pos,
                                        next,
                                        shape: None,
                                    });
                                }
                            }
                        }
                    } else {
                        let back_dir = Direction::ALL
                            .into_iter()
                            .find(|direction| {
                                direction.neighbor(pos, rows, cols)
                                    == Some(prev)
                            })
                            .expect("previous tile must be adjacent");

                        for shape in
                            get_valid_shapes(r, c, grid, rows, cols).rev()
                        {
                            if !shape.connects(back_dir) {
                                continue;
                            }
                            let next_dir = Direction::ALL
                                .into_iter()
                                .find(|&direction| {
                                    direction != back_dir
                                        && shape.connects(direction)
                                })
                                .expect(
                                    "trace shape must have two connections",
                                );
                            if let Some(next) =
                                next_dir.neighbor(pos, rows, cols)
                            {
                                steps.push(Step::Try {
                                    pos,
                                    next,
                                    shape: Some(shape),
                                });
                            }
                        }
                    }
                }
                Step::Try { pos, next, shape } => {
                    let next_index = scratch.index(next);
                    if visited[next_index] {
                        continue;
                    }
                    let mark = trail.len();
                    if let Some(shape) = shape {
                        grid[pos.0][pos.1] = shape;
                        trail.push(pos);
                        if !propagate_constraints(grid, &mut trail, mark) {
                            undo_assignments(
                                grid,
                                &mut trail,
                                mark,
                                &mut scratch,
                            );
                            continue;
                        }
                        // Keep cached masks in sync with this branch's assignments.
                        for &(r, c) in &trail[mark..] {
                            scratch.set_tile((r, c), grid[r][c]);
                        }
                        debug_assert!(
                            trail[mark..].iter().all(|&(r, c)| {
                                scratch.masks[scratch.index((r, c))]
                                    == grid[r][c].connections()
                            }),
                            "connectivity masks out of sync after assignment"
                        );
                    }
                    visited[next_index] = true;
                    visited_count += 1;
                    if shape.is_some()
                        && !remaining_connected(
                            &visited,
                            visited_count,
                            next,
                            start,
                            total,
                            &mut scratch,
                        )
                    {
                        visited[next_index] = false;
                        visited_count -= 1;
                        undo_assignments(
                            grid,
                            &mut trail,
                            mark,
                            &mut scratch,
                        );
                        continue;
                    }
                    steps.push(Step::Undo { next, mark });
                    steps.push(Step::Visit {
                        pos: next,
                        prev: pos,
                    });
                }
                Step::Undo { next, mark } => {
                    visited[scratch.index(next)] = false;
                    visited_count -= 1;
                    undo_assignments(grid, &mut trail, mark, &mut scratch);
                }
            }
        }
        debug_assert!(
            scratch.masks == ConnectivityScratch::new(grid).masks,
            "connectivity masks out of sync after failed search"
        );
        false
    }

    // Either direction around a loop visits the same tiles.
    let [Some(first), Some(other)] = get_neighbors(start, grid, rows, cols)
    else {
        return false;
    };
    if grid[first.0][first.1] == Tile::Obstruction
        || grid[other.0][other.1] == Tile::Obstruction
    {
        return false;
    }

    dfs(first, grid, start, total)
}

fn calculate_print_time(grid: &[Vec<Tile>]) -> i64 {
    let mut total: i64 = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, tile) in row.iter().enumerate() {
            if *tile != Tile::Obstruction && *tile != Tile::Damaged {
                let pos_factor = 1 + (r as i64) + 1000 * (c as i64);
                total += base_time(*tile) * pos_factor;
            }
        }
    }
    total
}

pub fn part_one(input: &str) -> i64 {
    let mut grid = parse_grid(input);

    deduce_part1(&mut grid);
    calculate_print_time(&grid)
}

pub fn part_two(input: &str) -> i64 {
    let mut grid = parse_grid(input);

    // First do part 1 deduction
    deduce_part1(&mut grid);

    // Then fill remaining damaged tiles to form one loop
    assert!(solve_loop(&mut grid), "failed to form a closed loop");

    calculate_print_time(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input = read_example(9, 1);
        assert_eq!(part_one(&input), 1853455);
    }

    #[test]
    fn example_part_two() {
        let input = read_example(9, 2);
        assert_eq!(part_two(&input), 2663193);
    }
}
