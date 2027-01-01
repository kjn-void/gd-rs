//! Warm/cold sort-only workflows, with an eviction walk written in safe Rust.
#![deny(unsafe_op_in_unsafe_fn)]

use std::cmp::Ordering;
use std::hint::black_box;
use std::sync::atomic::{Ordering as AtomicOrdering, fence};
use std::time::Instant;

use gd::{NullOrder, SortDirection, ValueRef};
use index_sort_bench::{C1, C2, C3, C4, C5, C6, C7, Table, gd_order, generate_rows, key_sort};

const ROWS: usize = 10_000;
const WARMUPS: usize = 3;

#[cfg(target_os = "macos")]
fn configure_qos() {
    // SDK sys/qos.h: qos_class_t is an unsigned integer and USER_INTERACTIVE is
    // 0x21. The standard library has no safe API to set this OS scheduling class.
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
        fn qos_class_self() -> u32;
    }

    const USER_INTERACTIVE: u32 = 0x21;

    // SAFETY: these are the documented scalar-only Darwin C signatures. The
    // class is a valid SDK constant, relative priority zero is in range, and
    // neither call accepts pointers or transfers ownership. Failure is checked
    // before any timing. The runtime read-back also verifies the requested class.
    let (status, actual) = unsafe {
        (
            pthread_set_qos_class_self_np(USER_INTERACTIVE, 0),
            qos_class_self(),
        )
    };

    assert_eq!(status, 0, "Cannot set user-interactive QoS");
    assert_eq!(actual, USER_INTERACTIVE, "QoS read-back differs");

    println!("# workload_qos=user_interactive");
}

struct Eviction(Vec<u8>);

impl Eviction {
    fn new(bytes: usize) -> Self {
        let mut result = Self(vec![0; bytes]);
        result.walk();
        result
    }

    fn walk(&mut self) {
        for _ in 0..2 {
            for position in (0..self.0.len()).step_by(64) {
                // An opaque mutable reference forces each load/store to memory.
                // This avoids unsafe volatile operations; verify the resulting
                // eviction independently with the dependent pointer probe.
                let cell = black_box(&mut self.0[position]);
                *cell = cell.wrapping_add(1);
            }
        }

        black_box(&mut self.0);
    }
}

#[derive(Default)]
struct Stats {
    n: usize,
    mean: f64,
    m2: f64,
    min: f64,
    max: f64,
}

impl Stats {
    fn add(&mut self, duration: f64) {
        self.n += 1;

        if self.n == 1 {
            self.min = duration;
        }

        self.min = self.min.min(duration);
        self.max = self.max.max(duration);
        let delta = duration - self.mean;
        self.mean += delta / self.n as f64;
        self.m2 += delta * (duration - self.mean);
    }

    fn print(&self, method: &str, column: usize, cold: bool) {
        let sd = if self.n > 1 {
            (self.m2 / (self.n - 1) as f64).sqrt()
        } else {
            0.0
        };
        println!(
            "{method},{column},{},{},{:.3},{:.3},{:.3},{sd:.3}",
            if cold {
                "cold"
            } else {
                "warm"
            },
            self.n,
            self.mean,
            self.min,
            self.max
        );
    }
}

fn measure<S>(
    state: &mut S,
    mut prepare: impl FnMut(&mut S),
    mut run: impl FnMut(&mut S),
    cold: bool,
    eviction: &mut Eviction,
    samples: usize,
) -> Stats {
    let mut stats = Stats::default();

    for iteration in 0..WARMUPS + samples {
        prepare(state);

        if cold {
            eviction.walk();
        }

        fence(AtomicOrdering::SeqCst);
        let start = Instant::now();
        run(state);
        let duration = start.elapsed().as_nanos() as f64;

        if iteration >= WARMUPS {
            stats.add(duration);
        }
    }

    stats
}

fn text(value: &str) {
    let bytes = value.as_bytes();

    for value in bytes.iter().step_by(64) {
        black_box(*value);
    }

    if let Some(last) = bytes.last() {
        black_box(*last);
    }
}

fn warm_raw(table: &Table) {
    for row in 0..table.len() {
        black_box(table.c1[row]);
        text(table.c2[row].as_str());
        black_box(table.c3[row]);
        black_box(table.c4[row]);
        black_box(table.c5[row]);
        black_box(table.c6[row]);
        text(table.c7[row].as_str());
    }
}

fn warm_gd(table: &gd::Table) {
    for row in 0..table.row_count() {
        for column in 0..7 {
            let value = table.cell(row, column).unwrap();

            if let ValueRef::String(value) = value {
                text(value);
            } else {
                black_box(value);
            }
        }
    }
}

type Row = (u64, String, u64, u64, i32, u32, String);

fn raw_rows(table: &Table) -> Vec<Row> {
    (0..table.len())
        .map(|r| {
            (
                table.c1[r],
                table.c2[r].to_string(),
                table.c3[r].to_bits(),
                table.c4[r].unwrap().to_bits(),
                table.c5[r].unwrap(),
                table.c6[r].unwrap(),
                table.c7[r].to_string(),
            )
        })
        .collect()
}

fn verify_gd(table: &gd::Table, source: &Table, column: usize, materialize: bool) {
    let order = table
        .row_order(column, SortDirection::Ascending, NullOrder::Last)
        .unwrap();
    let mut expected: Vec<_> = (0..source.len()).collect();
    expected.sort_by(|&a, &b| compare(source, column, a, b));

    assert_eq!(order.positions(), expected);

    if materialize {
        let result = table.copy_rows(order.positions()).unwrap();

        assert_eq!(result.row_count(), source.len());

        for (row, &original) in expected.iter().enumerate() {
            for column in 0..7 {
                assert_eq!(result.cell(row, column), table.cell(original, column));
            }
        }
    }
}

fn compare(table: &Table, column: usize, left_row: usize, right_row: usize) -> Ordering {
    match column {
        C1 => table.compare_rows::<C1>(left_row, right_row),
        C2 => table.compare_rows::<C2>(left_row, right_row),
        C3 => table.compare_rows::<C3>(left_row, right_row),
        C4 => table.compare_rows::<C4>(left_row, right_row),
        C5 => table.compare_rows::<C5>(left_row, right_row),
        C6 => table.compare_rows::<C6>(left_row, right_row),
        C7 => table.compare_rows::<C7>(left_row, right_row),
        _ => unreachable!(),
    }
}

fn probe(eviction: &mut Eviction, samples: usize, rotation: usize) {
    const COUNT: usize = 512;
    const STRIDE: usize = 16;

    let mut order: Vec<_> = (0..COUNT).collect();

    // Small deterministic Fisher-Yates shuffle, independent of fixture RNG.
    let mut random = 42u64;

    for i in (1..COUNT).rev() {
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        order.swap(i, (random as usize) % (i + 1));
    }

    let mut data = vec![0usize; COUNT * STRIDE];

    for i in 0..COUNT {
        data[order[i] * STRIDE] = order[(i + 1) % COUNT] * STRIDE;
    }

    let traverse = |data: &[usize]| {
        let mut position = 0;

        for _ in 0..COUNT {
            position = data[position];
        }

        black_box(position);
    };

    for n in 0..2 {
        let cold = (n + rotation) % 2 != 0;
        let stats = measure(
            &mut data,
            |data| {
                for _ in 0..4 {
                    traverse(data);
                }
            },
            |data| traverse(data),
            cold,
            eviction,
            samples,
        );

        stats.print("rust_probe", 0, cold);
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    configure_qos();
    let mut args = std::env::args().skip(1);
    let samples = args
        .next()
        .map_or(100, |s| s.parse::<usize>().unwrap());
    let rotation = args.next().map_or(0, |s| s.parse::<usize>().unwrap());

    // The size GD's all_s() flusher walks, from `cache_workflows_benchmark
    // --eviction-bytes`, so both languages evict the same amount.
    let eviction_bytes = args
        .next()
        .expect("usage: cache_workflows SAMPLES ROTATION EVICTION_BYTES")
        .parse::<usize>()
        .unwrap();

    assert!(samples > 0 && eviction_bytes > 0);

    println!(
        "# rows={ROWS} eviction_bytes={eviction_bytes} passes=2 stride=64 warmups={WARMUPS}"
    );
    println!("method,column,mode,samples,mean_ns,min_ns,max_ns,sd_ns");
    let mut eviction = Eviction::new(eviction_bytes);
    probe(&mut eviction, samples, rotation);
    let input = generate_rows(ROWS);
    let source = Table::from_source(&input);
    let gd_source = gd_order::from_source(&input);
    let mut reference = raw_rows(&source);
    reference.sort_unstable();
    let mut target = Table::with_capacity(ROWS);
    let sorts: [fn(&mut Table); 7] = [
        key_sort::<C1>,
        key_sort::<C2>,
        key_sort::<C3>,
        key_sort::<C4>,
        key_sort::<C5>,
        key_sort::<C6>,
        key_sort::<C7>,
    ];

    for (column, sort) in sorts.into_iter().enumerate() {
        for m in 0..3 {
            let method = (m + rotation) % 3;

            for n in 0..2 {
                let cold = (n + rotation + column + method) % 2 != 0;
                let stats = if method == 0 {
                    measure(
                        &mut target,
                        |target| {
                            target.append_from(&source);
                            warm_raw(target);
                        },
                        |target| {
                            sort(target);
                            black_box(target);
                        },
                        cold,
                        &mut eviction,
                        samples,
                    )
                } else {
                    measure(
                        &mut (),
                        |_| warm_gd(&gd_source),
                        |_| {
                            let order = gd_source
                                .row_order(column, SortDirection::Ascending, NullOrder::Last)
                                .unwrap();

                            if method == 1 {
                                black_box(order);
                            } else {
                                black_box(gd_source.copy_rows(order.positions()).unwrap());
                            }
                        },
                        cold,
                        &mut eviction,
                        samples,
                    )
                };

                stats.print(
                    ["rust_key", "gd_rs_view", "gd_rs_materialize"][method],
                    column,
                    cold,
                );

                if method == 0 {
                    assert!(
                        (1..target.len()).all(|r| compare(&target, column, r - 1, r).is_le())
                    );
                    let mut actual = raw_rows(&target);
                    actual.sort_unstable();
                    assert_eq!(actual, reference);
                } else {
                    verify_gd(&gd_source, &source, column, method == 2);
                }
            }
        }
    }

    println!("# full-row and stable-view verification passed");
}
