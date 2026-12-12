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

    const fn connections(self) -> u8 {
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

    const fn shape_table() -> [u8; 256] {
        let mut table = [0; 256];
        let mut required = 0;
        while required < 16 {
            let mut forbidden = 0;
            while forbidden < 16 {
                let mut i = 0;
                while i < Tile::SHAPES.len() {
                    let connections = Tile::SHAPES[i].connections();
                    if connections & required == required
                        && connections & forbidden == 0
                    {
                        table[((required << 4) | forbidden) as usize] |=
                            1 << i;
                    }
                    i += 1;
                }
                forbidden += 1;
            }
            required += 1;
        }
        table
    }

    fn connects(self, direction: Direction) -> bool {
        self.connections() & direction.bit() != 0
    }

    fn connectivity_mask(self) -> u8 {
        if self == Self::Damaged {
            0b1111
        } else {
            self.connections()
        }
    }
}

static SHAPE_TABLE: [u8; 256] = Tile::shape_table();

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
) -> impl DoubleEndedIterator<Item = Tile> + 'static {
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

struct Solver<'a> {
    grid: &'a mut [Vec<Tile>],
    start: Position,
    total: usize,
    rows: usize,
    cols: usize,
    // The zero-masked border lets flood-fill neighbors use fixed offsets.
    width: usize,
    masks: Vec<u8>,
    visited: Vec<bool>,
    visited_count: usize,
    seen: Vec<u32>,
    epoch: u32,
    pending: Vec<usize>,
    trail: Vec<Position>,
}

impl<'a> Solver<'a> {
    /// Returns None if tile colors are unbalanced or no known start exists.
    fn new(grid: &'a mut [Vec<Tile>]) -> Option<Self> {
        debug_assert!(Direction::ALL.iter().enumerate().all(
            |(index, &dir)| {
                dir as usize == index
                    && dir.opposite() as usize == (index ^ 1)
            }
        ));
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
            return None;
        }
        let start = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .find(|&(r, c)| {
                grid[r][c] != Tile::Obstruction && grid[r][c] != Tile::Damaged
            })?;
        let width = cols + 2;
        let size = (rows + 2) * width;
        let mut masks = vec![0; size];
        for (r, row) in grid.iter().enumerate() {
            for (c, &tile) in row.iter().take(cols).enumerate() {
                masks[(r + 1) * width + c + 1] = tile.connectivity_mask();
            }
        }
        Some(Self {
            grid,
            start,
            total: colors[0] + colors[1],
            rows,
            cols,
            width,
            masks,
            visited: vec![false; size],
            visited_count: 0,
            seen: vec![0; size],
            epoch: 0,
            pending: Vec::new(),
            trail: Vec::new(),
        })
    }

    fn index(&self, (r, c): Position) -> usize {
        (r + 1) * self.width + c + 1
    }

    fn assign(&mut self, pos: Position, shape: Tile) {
        debug_assert_eq!(self.grid[pos.0][pos.1], Tile::Damaged);
        debug_assert!(shape != Tile::Damaged && shape != Tile::Obstruction);
        let index = self.index(pos);
        self.grid[pos.0][pos.1] = shape;
        self.masks[index] = shape.connectivity_mask();
        self.trail.push(pos);
    }

    fn rollback_to(&mut self, mark: usize) {
        debug_assert!(mark <= self.trail.len());
        while self.trail.len() > mark {
            let pos = self.trail.pop().expect("trail length exceeds mark");
            let index = self.index(pos);
            self.grid[pos.0][pos.1] = Tile::Damaged;
            self.masks[index] = Tile::Damaged.connectivity_mask();
        }
    }

    fn visit(&mut self, pos: Position) {
        let index = self.index(pos);
        debug_assert!(!self.visited[index]);
        self.visited[index] = true;
        self.visited_count += 1;
    }

    fn unvisit(&mut self, pos: Position) {
        let index = self.index(pos);
        debug_assert!(self.visited[index]);
        self.visited[index] = false;
        self.visited_count -= 1;
    }

    fn fitting_shapes(&self, index: usize) -> u8 {
        let mut required = 0u8;
        let mut forbidden = 0u8;
        let neighbors =
            [index - self.width, index + self.width, index - 1, index + 1];
        for (direction, next) in neighbors.into_iter().enumerate() {
            let mask = self.masks[next];
            if mask == 0b1111 {
                continue;
            }
            if mask & (1 << (direction ^ 1)) != 0 {
                required |= 1 << direction;
            } else {
                forbidden |= 1 << direction;
            }
        }
        SHAPE_TABLE[(required << 4 | forbidden) as usize]
    }

    fn propagate(&mut self, from: usize) -> bool {
        let mut index = from;
        while index < self.trail.len() {
            let centre = self.index(self.trail[index]);
            index += 1;
            for next in [
                centre - self.width,
                centre + self.width,
                centre - 1,
                centre + 1,
            ] {
                if self.masks[next] != 0b1111 {
                    continue;
                }
                let valid = self.fitting_shapes(next);
                match valid.count_ones() {
                    0 => return false,
                    1 => self.assign(
                        (next / self.width - 1, next % self.width - 1),
                        Tile::SHAPES[valid.trailing_zeros() as usize],
                    ),
                    _ => {}
                }
            }
        }
        true
    }

    fn dead_end_near(&self, head: usize, prev: usize) -> bool {
        let start = self.index(self.start);
        for centre in [head, prev] {
            for u in [
                centre - self.width,
                centre + self.width,
                centre - 1,
                centre + 1,
            ] {
                let mask = self.masks[u];
                if mask == 0 || self.visited[u] {
                    continue;
                }
                let neighbors =
                    [u - self.width, u + self.width, u - 1, u + 1];
                let usable = neighbors
                    .into_iter()
                    .enumerate()
                    .filter(|&(direction, v)| {
                        mask & (1 << direction) != 0
                            && self.masks[v] & (1 << (direction ^ 1)) != 0
                            && (!self.visited[v] || v == head || v == start)
                    })
                    .count();
                if usable < 2 {
                    return true;
                }
            }
        }
        false
    }

    fn remaining_connected(&mut self, current: Position) -> bool {
        if self.epoch == u32::MAX {
            self.seen.fill(0);
            self.epoch = 1;
        } else {
            self.epoch += 1;
        }
        let epoch = self.epoch;
        let current = self.index(current);
        let start = self.index(self.start);
        self.pending.clear();
        self.pending.push(current);
        self.seen[current] = epoch;
        let mut reached = 0;

        while let Some(index) = self.pending.pop() {
            reached += 1;
            // The start is the endpoint, not a bridge between remaining regions.
            if index == start {
                continue;
            }

            let neighbors = [
                index - self.width,
                index + self.width,
                index - 1,
                index + 1,
            ];
            let mask = self.masks[index];
            for (direction, next) in neighbors.into_iter().enumerate() {
                if mask & (1 << direction) == 0
                    || self.seen[next] == epoch
                    || (next != start && self.visited[next])
                    || self.masks[next] & (1 << (direction ^ 1)) == 0
                {
                    continue;
                }
                self.seen[next] = epoch;
                self.pending.push(next);
            }
        }

        // The current tile and start are counted in both visited and reached.
        reached == self.total - self.visited_count + 2
    }
    fn get_neighbors(&self, pos: Position) -> [Option<Position>; 2] {
        let rows = self.rows;
        let cols = self.cols;
        let tile = self.grid[pos.0][pos.1];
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

    fn close_loop(&mut self, pos: Position, prev: Position) -> bool {
        let rows = self.rows;
        let cols = self.cols;
        if prev == self.start
            || !self.get_neighbors(self.start).contains(&Some(pos))
        {
            return false;
        }

        let (r, c) = pos;
        if self.grid[r][c] == Tile::Damaged {
            let mark = self.trail.len();
            for shape in get_valid_shapes(r, c, self.grid, rows, cols) {
                self.assign(pos, shape);
                let neighbors = self.get_neighbors(pos);
                if neighbors.contains(&Some(prev))
                    && neighbors.contains(&Some(self.start))
                {
                    return true;
                }
                self.rollback_to(mark);
            }
            false
        } else {
            let neighbors = self.get_neighbors(pos);
            neighbors.contains(&Some(prev))
                && neighbors.contains(&Some(self.start))
        }
    }

    fn search(&mut self, first: Position) -> bool {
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

        let rows = self.rows;
        let cols = self.cols;
        let mut steps = vec![Step::Visit {
            pos: first,
            prev: self.start,
        }];
        while let Some(step) = steps.pop() {
            match step {
                Step::Visit { pos, prev } => {
                    let (r, c) = pos;
                    if self.visited_count == self.total {
                        if self.close_loop(pos, prev) {
                            return true;
                        }
                        continue;
                    }

                    if self.grid[r][c] != Tile::Damaged {
                        let neighbors = self.get_neighbors(pos);
                        if neighbors.contains(&Some(prev)) {
                            for next in neighbors.into_iter().flatten().rev()
                            {
                                if next != prev
                                    && self.grid[next.0][next.1]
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

                        let valid = self.fitting_shapes(self.index(pos));
                        for shape in Tile::SHAPES
                            .into_iter()
                            .enumerate()
                            .rev()
                            .filter_map(|(i, shape)| {
                                (valid & (1 << i) != 0).then_some(shape)
                            })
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
                    if self.visited[self.index(next)] {
                        continue;
                    }
                    let mark = self.trail.len();
                    if let Some(shape) = shape {
                        self.assign(pos, shape);
                        if !self.propagate(mark) {
                            self.rollback_to(mark);
                            continue;
                        }
                    }
                    self.visit(next);
                    if self.dead_end_near(self.index(next), self.index(pos))
                        || (shape.is_some()
                            && !self.remaining_connected(next))
                    {
                        self.unvisit(next);
                        self.rollback_to(mark);
                        continue;
                    }
                    steps.push(Step::Undo { next, mark });
                    steps.push(Step::Visit {
                        pos: next,
                        prev: pos,
                    });
                }
                Step::Undo { next, mark } => {
                    self.unvisit(next);
                    self.rollback_to(mark);
                }
            }
        }
        false
    }

    fn run(&mut self) -> bool {
        // Either direction around a loop visits the same tiles.
        let [Some(first), Some(other)] = self.get_neighbors(self.start)
        else {
            return false;
        };
        if self.grid[first.0][first.1] == Tile::Obstruction
            || self.grid[other.0][other.1] == Tile::Obstruction
        {
            return false;
        }

        self.visit(self.start);
        self.visit(first);
        let solved = self.search(first);
        debug_assert!(
            solved || self.trail.is_empty(),
            "failed search left assignments in trail"
        );
        #[cfg(debug_assertions)]
        self.check_invariants();
        solved
    }

    #[cfg(debug_assertions)]
    fn check_invariants(&self) {
        let mut masks = vec![0; self.masks.len()];
        for (r, row) in self.grid.iter().enumerate() {
            for (c, &tile) in row.iter().take(self.cols).enumerate() {
                masks[self.index((r, c))] = tile.connectivity_mask();
            }
        }
        debug_assert!(self.masks == masks, "connectivity masks out of sync");
        debug_assert_eq!(
            self.visited_count,
            self.visited.iter().filter(|&&visited| visited).count(),
            "visited count out of sync"
        );
    }
}

/// Part 2: Fill remaining damaged tiles to form a single closed loop using DFS.
fn solve_loop(grid: &mut [Vec<Tile>]) -> bool {
    Solver::new(grid).is_some_and(|mut solver| solver.run())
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
