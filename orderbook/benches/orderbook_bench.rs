use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use orderbook::btree::BTreeBook;
use orderbook::vec::VecBook;
use rand::{Rng, SeedableRng, rngs::StdRng};
use rust_decimal::Decimal;
use std::hint::black_box;
use types::{
    Level,
    book::{DepthSnapshot, DepthUpdate},
};

fn gen_levels(rng: &mut StdRng, n: usize, start: i64) -> Vec<Level> {
    (0..n)
        .map(|i| Level {
            price: Decimal::new(start + i as i64, 0),
            quantity: Decimal::new(rng.random_range(0..1_000_000), 0),
        })
        .collect()
}

fn gen_snapshot(n: usize) -> DepthSnapshot {
    let mut rng = StdRng::seed_from_u64(42);
    DepthSnapshot {
        bids: gen_levels(&mut rng, n, 100_000),
        asks: gen_levels(&mut rng, n, 110_000),
    }
}

fn gen_update(n: usize) -> DepthUpdate {
    let mut rng = StdRng::seed_from_u64(43);
    DepthUpdate {
        bids: gen_levels(&mut rng, n, 100_000),
        asks: gen_levels(&mut rng, n, 110_000),
    }
}

fn bench_from_snapshot(c: &mut Criterion) {
    let snap = gen_snapshot(5_000);

    let mut group = c.benchmark_group("from_snapshot");
    group.bench_function("vec", |b| {
        b.iter_batched(
            || snap.clone(),
            |snap| black_box(VecBook::from_snapshot(snap)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("btree", |b| {
        b.iter_batched(
            || snap.clone(),
            |snap| black_box(BTreeBook::from_snapshot(snap)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_apply_update(c: &mut Criterion) {
    let snapshot = gen_snapshot(5_000);

    let mut group = c.benchmark_group("apply_update");
    for &update_size in &[1, 2, 5, 10, 20, 50, 100, 200, 500] {
        let update = gen_update(update_size);

        group.bench_function(BenchmarkId::new("vec", update_size), |b| {
            b.iter_batched(
                || (VecBook::from_snapshot(snapshot.clone()), update.clone()),
                |(mut book, update)| book.apply_update(black_box(update)),
                BatchSize::SmallInput,
            )
        });

        group.bench_function(BenchmarkId::new("btree", update_size), |b| {
            b.iter_batched(
                || (BTreeBook::from_snapshot(snapshot.clone()), update.clone()),
                |(mut book, update)| book.apply_update(black_box(update)),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn bench_best_bid(c: &mut Criterion) {
    let snapshot = gen_snapshot(5_000);

    let mut group = c.benchmark_group("best_bid");

    let vec_book = VecBook::from_snapshot(snapshot.clone());
    group.bench_function("vec", |b| b.iter(|| black_box(vec_book.best_bid())));

    let btree_book = BTreeBook::from_snapshot(snapshot.clone());
    group.bench_function("btree", |b| b.iter(|| black_box(btree_book.best_bid())));

    group.finish();
}

fn bench_best_ask(c: &mut Criterion) {
    let snapshot = gen_snapshot(5_000);

    let mut group = c.benchmark_group("best_ask");

    let vec_book = VecBook::from_snapshot(snapshot.clone());
    group.bench_function("vec", |b| b.iter(|| black_box(vec_book.best_ask())));

    let btree_book = BTreeBook::from_snapshot(snapshot.clone());
    group.bench_function("btree", |b| b.iter(|| black_box(btree_book.best_ask())));

    group.finish();
}

criterion_group!(
    benches,
    bench_from_snapshot,
    bench_apply_update,
    bench_best_bid,
    bench_best_ask
);
criterion_main!(benches);
