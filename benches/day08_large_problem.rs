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

// Pseudo-random point generator for realistic input
fn generate_large_input(point_count: usize) -> Vec<Point> {
    let mut x = 12345u64;
    (0..point_count)
        .map(|_| {
            x = (x.wrapping_mul(1103515245).wrapping_add(12345))
                % (1u64 << 31);
            Point {
                x: ((x as i64) % 100000) - 50000,
                y: (((x.wrapping_mul(2654435761)) as i64) % 100000) - 50000,
                z: (((x.wrapping_mul(2246822519)) as i64) % 100000) - 50000,
            }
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

fn benchmark_large_problem(c: &mut Criterion) {
    // Generate ~1000 points like the real problem
    let points = generate_large_input(1000);
    let k = 1000; // k = 1000 like the real problem

    let mut group = c.benchmark_group("day08_large_problem");
    group.sample_size(10); // Smaller sample size because each run is more expensive
    group.measurement_time(std::time::Duration::from_secs(10));

    group.bench_function("old_heap_approach", |b| {
        b.iter(|| get_k_smallest_edges_heap(&points, k))
    });

    group.bench_function("new_threshold_approach", |b| {
        b.iter(|| get_k_smallest_edges_threshold(&points, k))
    });

    group.finish();
}

criterion_group!(benches, benchmark_large_problem);
criterion_main!(benches);
