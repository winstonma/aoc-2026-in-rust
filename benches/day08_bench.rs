use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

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

fn bench_part1(c: &mut Criterion) {
    let points = generate_test_points(500);

    c.bench_function("part1_original_heap", |b| {
        b.iter(|| {
            let k = 1000;
            let n = points.len();
            let mut heap = std::collections::BinaryHeap::with_capacity(k + 1);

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

            black_box(edges)
        })
    });

    c.bench_function("part1_optimized_packed_select", |b| {
        b.iter(|| {
            let k = 1000;
            let n = points.len();
            debug_assert!(n <= 1024);
            let mut keys = Vec::with_capacity(n * (n - 1) / 2);
            for i in 0..n {
                for j in i + 1..n {
                    let d = points[i].distance_squared(&points[j]) as u64;
                    debug_assert!(d < 1 << 44);
                    keys.push(d << 20 | (i as u64) << 10 | j as u64);
                }
            }
            let k = k.min(keys.len());
            if k > 0 && k < keys.len() {
                keys.select_nth_unstable(k - 1);
                keys.truncate(k);
            }
            keys.sort_unstable();
            let edges: Vec<_> = keys
                .iter()
                .map(|&e| {
                    (
                        (e >> 20) as i64,
                        (e >> 10 & 1023) as usize,
                        (e & 1023) as usize,
                    )
                })
                .collect();

            black_box(edges)
        })
    });
}

fn bench_part2(c: &mut Criterion) {
    let points = generate_test_points(500);

    c.bench_function("part2_original_prim_bitvec", |b| {
        b.iter(|| {
            let n = points.len();
            let mut min_dists = vec![i64::MAX; n];
            let mut parent = vec![0; n];
            let mut visited = vec![false; n];
            let mut max_edge = (i64::MIN, 0usize, 0usize);

            min_dists[0] = 0;

            for _ in 0..n {
                let mut u = usize::MAX;
                let mut current_min_dist = i64::MAX;

                for i in 0..n {
                    if !visited[i] && min_dists[i] < current_min_dist {
                        current_min_dist = min_dists[i];
                        u = i;
                    }
                }

                if u == usize::MAX {
                    break;
                }

                visited[u] = true;

                if u != 0 {
                    let p1 = parent[u].min(u);
                    let p2 = parent[u].max(u);
                    max_edge = max_edge.max((current_min_dist, p1, p2));
                }

                for v in 0..n {
                    if !visited[v] {
                        let d = points[u].distance_squared(&points[v]);
                        if d < min_dists[v] {
                            min_dists[v] = d;
                            parent[v] = u;
                        }
                    }
                }
            }

            black_box(points[max_edge.1].x * points[max_edge.2].x)
        })
    });

    c.bench_function("part2_optimized_compact_prim", |b| {
        b.iter(|| {
            let n = points.len();
            let mut id: Vec<usize> = (1..n).collect();
            let mut xs: Vec<i64> = id.iter().map(|&i| points[i].x).collect();
            let mut ys: Vec<i64> = id.iter().map(|&i| points[i].y).collect();
            let mut zs: Vec<i64> = id.iter().map(|&i| points[i].z).collect();
            let mut best = vec![i64::MAX; n - 1];
            let mut par = vec![0usize; n - 1];

            let (mut ux, mut uy, mut uz, mut uid) =
                (points[0].x, points[0].y, points[0].z, 0usize);
            let mut max_edge = (i64::MIN, 0usize, 0usize);

            while !id.is_empty() {
                let (mut arg, mut arg_d) = (0, i64::MAX);
                for k in 0..id.len() {
                    let dx = xs[k] - ux;
                    let dy = ys[k] - uy;
                    let dz = zs[k] - uz;
                    let d = dx * dx + dy * dy + dz * dz;
                    if d < best[k] {
                        best[k] = d;
                        par[k] = uid;
                    }
                    if best[k] < arg_d {
                        arg_d = best[k];
                        arg = k;
                    }
                }

                let (p, v) = (par[arg], id[arg]);
                max_edge = max_edge.max((arg_d, p.min(v), p.max(v)));
                (ux, uy, uz, uid) = (xs[arg], ys[arg], zs[arg], v);

                id.swap_remove(arg);
                xs.swap_remove(arg);
                ys.swap_remove(arg);
                zs.swap_remove(arg);
                best.swap_remove(arg);
                par.swap_remove(arg);
            }

            black_box(points[max_edge.1].x * points[max_edge.2].x)
        })
    });
}

criterion_group!(benches, bench_part1, bench_part2);
criterion_main!(benches);
