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

fn generate_test_points(count: usize) -> Vec<Point> {
    let mut x = 42u64;
    (0..count)
        .map(|_| {
            x = (x.wrapping_mul(1103515245).wrapping_add(12345))
                % (1u64 << 31);
            Point {
                x: (x as i64) % 1000,
                y: (x.wrapping_mul(2654435761) as i64) % 1000,
                z: (x.wrapping_mul(2246822519) as i64) % 1000,
            }
        })
        .collect()
}

// Original: BinaryHeap with tuple comparisons
fn get_k_smallest_edges_original(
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

    let mut edges = heap.into_vec();
    edges.sort_by(|a, b| {
        a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2))
    });
    edges
}

// Variant 1: BinaryHeap<u64> with packed keys
fn get_k_smallest_edges_packed_heap(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    let n = points.len();

    for i in 0..n {
        for j in i + 1..n {
            let d = points[i].distance_squared(&points[j]) as u64;
            let key = d << 20 | (i as u64) << 10 | j as u64;

            if heap.len() < k {
                heap.push(key);
            } else if let Some(&max_key) = heap.peek() {
                if key < max_key {
                    heap.pop();
                    heap.push(key);
                }
            }
        }
    }

    let mut keys = heap.into_vec();
    keys.sort_unstable();
    keys.iter()
        .map(|&e| {
            (
                (e >> 20) as i64,
                (e >> 10 & 1023) as usize,
                (e & 1023) as usize,
            )
        })
        .collect()
}

// Variant 2: Threshold-based filtering with small buffer
fn get_k_smallest_edges_threshold(
    points: &[Point],
    k: usize,
) -> Vec<(i64, usize, usize)> {
    let n = points.len();
    if k == 0 || n < 2 {
        return Vec::new();
    }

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

fn bench_part1_variants(c: &mut Criterion) {
    let points = generate_test_points(500);
    let k = 1000;

    c.bench_function("part1_original_tuple_heap", |b| {
        b.iter(|| {
            let result = get_k_smallest_edges_original(&points, k);
            std::hint::black_box(result)
        })
    });

    c.bench_function("part1_packed_u64_heap", |b| {
        b.iter(|| {
            let result = get_k_smallest_edges_packed_heap(&points, k);
            std::hint::black_box(result)
        })
    });

    c.bench_function("part1_threshold_buffer", |b| {
        b.iter(|| {
            let result = get_k_smallest_edges_threshold(&points, k);
            std::hint::black_box(result)
        })
    });
}

criterion_group!(benches, bench_part1_variants);
criterion_main!(benches);
