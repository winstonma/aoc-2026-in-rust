use criterion::{criterion_group, criterion_main, Criterion};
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

// Original: BinaryHeap with tuple comparisons
fn get_k_smallest_edges_heap(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    let n = points.len();

    for i in 0..n {
        for j in (i + 1)..n {
            let dist = points[i].distance_squared(&points[j]);

            if heap.len() < k {
                heap.push((dist, i, j));
            } else if let Some(&(max_dist, _, _)) = heap.peek() {
                if dist < max_dist {
                    heap.pop();
                    heap.push((dist, i, j));
                }
            }
        }
    }

    let mut result: Vec<_> = heap.into_iter().collect();
    result.sort_unstable();
    result
}

// New: Threshold-based with small buffer
fn get_k_smallest_edges_threshold(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    let n = points.len();
    assert!(n <= 1024, "Point count must be <= 1024 for packing");
    if k == 0 || n < 2 {
        return Vec::new();
    }

    // Validate distance bounds
    let span = |f: fn(&Point) -> i64| {
        let (lo, hi) =
            points.iter().fold((i64::MAX, i64::MIN), |(lo, hi), p| {
                (lo.min(f(p)), hi.max(f(p)))
            });
        (hi - lo) as u64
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

fn benchmark_real_input(c: &mut Criterion) {
    // Load example input from the hardcoded examples in lib.rs
    // We'll generate similar data or use a static string of example data
    let example_input = "0,0,0\n3,4,5\n1,1,1\n0,5,10\n5,5,5\n-5,-5,-5\n10,10,10\n-10,-10,-10\n100,100,100\n1,2,3\n2,3,4\n3,4,5\n-1,-2,-3\n5,10,15\n-5,-10,-15\n0,0,0\n999,999,999\n-999,-999,-999\n123,456,789\n-123,-456,-789";

    let points = parse_points(example_input);
    let k = if points.len() == 20 { 10 } else { 1000 };

    let mut group = c.benchmark_group("day08_real_input");
    group.sample_size(100);

    group.bench_function("old_heap_approach", |b| {
        b.iter(|| get_k_smallest_edges_heap(&points, k))
    });

    group.bench_function("new_threshold_approach", |b| {
        b.iter(|| get_k_smallest_edges_threshold(&points, k))
    });

    group.finish();
}

criterion_group!(benches, benchmark_real_input);
criterion_main!(benches);
