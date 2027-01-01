//! Reproduce the hot-cache linear lookups in SweClockers post 21316263.

use std::hint::black_box;
use std::sync::atomic::{Ordering, fence};
use std::time::Instant;

use gd::{Argument, ArgumentIndex, Arguments, Value};

const REPEAT: usize = 200;
const WARMUPS: usize = 3;

#[cfg(target_os = "macos")]
fn configure_qos() {
    // Darwin SDK sys/qos.h and pthread/qos.h define these scalar-only APIs.
    // std has no safe API for requesting the scheduling class on macOS.
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
        fn qos_class_self() -> u32;
    }

    const USER_INTERACTIVE: u32 = 0x21;

    // SAFETY: the signatures match the SDK. The class and priority are valid,
    // and neither function takes pointers or transfers ownership. Check both
    // the return code and requested-class read-back before constructing data.
    let (status, actual) = unsafe {
        (
            pthread_set_qos_class_self_np(USER_INTERACTIVE, 0),
            qos_class_self(),
        )
    };

    assert_eq!(status, 0, "Cannot set user-interactive QoS");
    assert_eq!(actual, USER_INTERACTIVE, "QoS read-back differs");

    eprintln!("verified workload_qos=user_interactive affinity=none");
}

fn fixture(argument_count: usize) -> (Arguments, Vec<String>) {
    let names: Vec<_> = (0..argument_count)
        .map(|position| format!("key_{position}"))
        .collect();
    let mut arguments = Arguments::with_capacity(argument_count);

    for (position, name) in names.iter().enumerate() {
        match position % 3 {
            0 => arguments.push_named(name.as_str(), i32::try_from(position).unwrap()),
            1 => arguments.push_named(
                name.as_str(),
                f64::from(u32::try_from(position).unwrap()) * 1.5,
            ),
            _ => arguments.push_named(name.as_str(), "some text value"),
        }
    }

    assert_eq!(arguments.len(), argument_count);

    for (position, name) in names.iter().enumerate() {
        let argument = arguments
            .get_named(name)
            .expect("missing inserted key");

        assert_eq!(argument.name(), Some(name.as_str()));

        match (position % 3, argument.value()) {
            (0, Value::I32(value)) => assert_eq!(*value, i32::try_from(position).unwrap()),
            (1, Value::F64(value)) => {
                assert_eq!(*value, f64::from(u32::try_from(position).unwrap()) * 1.5);
            }
            (2, Value::String(value)) => assert_eq!(value.as_str(), "some text value"),
            _ => panic!("wrong value type"),
        }
    }

    assert!(arguments.get_named("key_missing").is_none());

    (arguments, names)
}

#[inline]
fn lookup(arguments: &Arguments, name: &str) -> usize {
    // Opaque inputs and output on EVERY lookup prevent a repeated pure search
    // from being hoisted out of the 200-iteration inner loop.
    black_box(black_box(arguments).get_named(black_box(name)))
        .map_or(0, |argument| argument as *const Argument as usize)
}

#[inline]
fn lookup_index(index: &ArgumentIndex<'_>, name: &str) -> usize {
    black_box(black_box(index).get_named(black_box(name)))
        .map_or(0, |argument| argument as *const Argument as usize)
}

#[inline(never)]
fn find_all(find: &impl Fn(&str) -> usize, names: &[String]) -> usize {
    let mut sum = 0_usize;

    for name in names {
        sum = sum.wrapping_add(find(name));
    }

    black_box(sum)
}

#[inline(never)]
fn find_repeated(find: &impl Fn(&str) -> usize, name: &str) -> usize {
    let mut sum = 0_usize;

    for _ in 0..REPEAT {
        sum = sum.wrapping_add(find(name));
    }

    black_box(sum)
}

fn measure(mut work: impl FnMut() -> usize, samples: usize) -> (f64, f64, f64, f64) {
    for _ in 0..WARMUPS {
        fence(Ordering::SeqCst);
        let start = Instant::now();
        black_box(work());
        black_box(start.elapsed());
    }

    let mut mean = 0.0;
    let mut m2 = 0.0;
    let mut minimum = f64::INFINITY;
    let mut maximum = 0.0_f64;

    for i in 1..=samples {
        fence(Ordering::SeqCst);
        let start = Instant::now();
        black_box(work());
        let ns = start.elapsed().as_secs_f64() * 1e9;
        minimum = minimum.min(ns);
        maximum = maximum.max(ns);
        let delta = ns - mean;
        mean += delta / i as f64;
        m2 += delta * (ns - mean);
    }

    (mean, minimum, maximum, (m2 / (samples - 1) as f64).sqrt())
}

fn measure_lookup(
    find: impl Fn(&str) -> usize,
    names: &[String],
    scenario: &str,
    samples: usize,
) -> (usize, (f64, f64, f64, f64)) {
    match scenario {
        "all" => (names.len(), measure(|| find_all(&find, names), samples)),
        "first" => (REPEAT, measure(|| find_repeated(&find, &names[0]), samples)),
        "last" => (
            REPEAT,
            measure(|| find_repeated(&find, names.last().unwrap()), samples),
        ),
        "missing" => (
            REPEAT,
            measure(|| find_repeated(&find, "key_missing"), samples),
        ),
        _ => panic!("unknown scenario"),
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    configure_qos();
    let args: Vec<_> = std::env::args().collect();

    assert!(
        args.len() == 6,
        "Usage: arguments-find-bench linear|ahash|build SCENARIO SAMPLES COUNT BATCH"
    );

    let implementation = args[1].as_str();
    let scenario = args[2].as_str();
    let samples: usize = args[3].parse().unwrap();
    let count: usize = args[4].parse().unwrap();
    let batch: usize = args[5].parse().unwrap();

    assert!(samples > 1 && count > 0 && count <= i32::MAX as usize);

    let (arguments, names) = fixture(count);
    eprintln!(
        "verified rust: entries={} entry_bytes={} used_entry_bytes={} reserved_entry_bytes={} object_bytes={}; names and 15-byte text inline",
        arguments.len(),
        std::mem::size_of::<Argument>(),
        arguments.len() * std::mem::size_of::<Argument>(),
        arguments.capacity() * std::mem::size_of::<Argument>(),
        std::mem::size_of::<Arguments>(),
    );
    let (find_count, result) = match implementation {
        "linear" => measure_lookup(|name| lookup(&arguments, name), &names, scenario, samples),
        "ahash" => {
            let index = arguments.index();

            for name in &names {
                assert!(std::ptr::eq(
                    index.get_named(name).unwrap(),
                    arguments.get_named(name).unwrap(),
                ));
            }

            assert!(index.get_named("key_missing").is_none());

            eprintln!(
                "verified ahash: {} distinct names; index construction excluded from lookup timing",
                index.distinct_name_count()
            );

            measure_lookup(|name| lookup_index(&index, name), &names, scenario, samples)
        }
        "build" => {
            assert_eq!(scenario, "build");

            (
                1,
                measure(
                    || {
                        let index = black_box(&arguments).index();
                        let count = black_box(&index).distinct_name_count();
                        drop(black_box(index));
                        count
                    },
                    samples,
                ),
            )
        }
        _ => panic!("unknown implementation"),
    };
    println!(
        "rust-{implementation},guarded,{scenario},{count},{samples},{WARMUPS},{find_count},{batch},{:.9},{:.9},{:.9},{:.9},{:.9}",
        result.0,
        result.0 / find_count as f64,
        result.1,
        result.2,
        result.3,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn requested_qos_is_confirmed_by_the_operating_system() {
        configure_qos();
    }

    #[test]
    fn fixture_matches_mixed_values_and_linear_lookup_results() {
        let (arguments, names) = fixture(50);

        assert_ne!(lookup(&arguments, &names[0]), 0);
        assert_ne!(lookup(&arguments, names.last().unwrap()), 0);
        assert_eq!(lookup(&arguments, "key_missing"), 0);
        assert_eq!(
            find_all(&|name| lookup(&arguments, name), &names),
            arguments.iter().fold(0_usize, |sum, argument| {
                sum.wrapping_add(argument as *const Argument as usize)
            }),
        );
        assert_eq!(
            find_repeated(&|name| lookup(&arguments, name), &names[0]),
            lookup(&arguments, &names[0]).wrapping_mul(REPEAT),
        );
    }

    #[test]
    fn ahash_returns_the_same_arguments_including_first_duplicate() {
        let (mut arguments, names) = fixture(50);
        arguments.push_named("key_0", "duplicate");
        let index = arguments.index();

        for name in names {
            assert_eq!(lookup_index(&index, &name), lookup(&arguments, &name));
        }

        assert_eq!(lookup_index(&index, "key_missing"), 0);
        assert_eq!(index.distinct_name_count(), 50);
    }
}
