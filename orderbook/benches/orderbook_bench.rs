use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use orderbook::book::OrderBook;
use orderbook::btree::BTreeBook;
use orderbook::vec::VecBook;
use orderbook::vec_linear::VecLinearBook;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::IteratorRandom};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::hint::black_box;
use types::{
    Level,
    book::{DepthSnapshot, DepthUpdate},
};

fn gen_levels<F>(rng: &mut StdRng, n: usize, start: Decimal, gen_price: F) -> Vec<Level>
where
    F: Fn(Decimal, Decimal) -> Decimal,
{
    (0..n)
        .map(|i| Level {
            price: gen_price(start, Decimal::new(i as i64, 0)),
            quantity: Decimal::new(rng.random_range(1..1_000_000), 0),
        })
        .collect()
}

fn gen_clear_levels(mut rng: &mut StdRng, levels: &Vec<Level>, n: usize) -> Vec<Level> {
    levels
        .iter()
        .choose_multiple(&mut rng, n)
        .iter()
        .map(|l| Level {
            price: l.price,
            quantity: Decimal::ZERO,
        })
        .collect()
}

fn gen_snapshot(n: usize, best_bid: Decimal, best_ask: Decimal) -> DepthSnapshot {
    let mut rng = StdRng::seed_from_u64(42);
    DepthSnapshot {
        bids: gen_levels(&mut rng, n, best_bid, |s, i| s - i),
        asks: gen_levels(&mut rng, n, best_ask, |s, i| s + i),
    }
}

fn gen_nonzero_update(n: usize, best_bid: Decimal, best_ask: Decimal) -> DepthUpdate {
    let mut rng = StdRng::seed_from_u64(43);
    DepthUpdate {
        bids: gen_levels(&mut rng, n, best_bid, |s, i| s - i),
        asks: gen_levels(&mut rng, n, best_ask, |s, i| s + i),
    }
}

fn gen_clear_update(snapshot: &DepthSnapshot, n: usize) -> DepthUpdate {
    let mut rng = StdRng::seed_from_u64(44);
    DepthUpdate {
        bids: gen_clear_levels(&mut rng, &snapshot.bids, n),
        asks: gen_clear_levels(&mut rng, &snapshot.asks, n),
    }
}

fn bench_from_snapshot<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    let mut group = c.benchmark_group("from_snapshot");
    group.bench_function(book_type, |b| {
        b.iter_batched(
            || snapshot.clone(),
            |snapshot| black_box(B::from_snapshot(snapshot)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_apply_update<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    let mut group = c.benchmark_group("apply_update");
    for &update_size in &[1, 2, 5, 10, 20, 50, 100, 200, 500] {
        let update = gen_nonzero_update(update_size, best_bid, best_ask);

        group.bench_function(BenchmarkId::new(book_type, update_size), |b| {
            b.iter_batched(
                || (B::from_snapshot(snapshot.clone()), update.clone()),
                |(mut book, update)| book.apply_update(black_box(update)),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn bench_apply_clear_update<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    let mut group = c.benchmark_group("apply_clear_update");
    for &update_size in &[1, 2, 5, 10, 20, 50, 100, 200, 500] {
        let update = gen_clear_update(&snapshot, update_size);

        group.bench_function(BenchmarkId::new(book_type, update_size), |b| {
            b.iter_batched(
                || (B::from_snapshot(snapshot.clone()), update.clone()),
                |(mut book, update)| book.apply_update(black_box(update)),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn bench_insert_best_bid<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100_001),
            quantity: dec!(1.0),
        }],
        asks: vec![],
    };

    let mut group = c.benchmark_group("insert_best_bid");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_insert_best_ask<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: dec!(199_999),
            quantity: dec!(1.0),
        }],
    };

    let mut group = c.benchmark_group("insert_best_ask");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_insert_worst_bid<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(90_000),
            quantity: dec!(1.0),
        }],
        asks: vec![],
    };

    let mut group = c.benchmark_group("insert_worst_bid");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_insert_worst_ask<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: dec!(210_000),
            quantity: dec!(1.0),
        }],
    };

    let mut group = c.benchmark_group("insert_worst_ask");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}
fn bench_best_bid<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    let mut group = c.benchmark_group("best_bid");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| b.iter(|| black_box(book.best_bid())));

    group.finish();
}

fn bench_best_ask<B: OrderBook>(c: &mut Criterion, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    let mut group = c.benchmark_group("best_ask");

    let book = B::from_snapshot(snapshot.clone());
    group.bench_function(book_type, |b| b.iter(|| black_box(book.best_ask())));

    group.finish();
}

fn run_benches(c: &mut Criterion) {
    bench_from_snapshot::<BTreeBook>(c, "btree");
    bench_from_snapshot::<VecBook>(c, "vec");
    bench_from_snapshot::<VecLinearBook>(c, "vec_linear");

    bench_apply_update::<BTreeBook>(c, "btree");
    bench_apply_update::<VecBook>(c, "vec");
    bench_apply_update::<VecLinearBook>(c, "vec_linear");

    bench_apply_clear_update::<BTreeBook>(c, "btree");
    bench_apply_clear_update::<VecBook>(c, "vec");
    bench_apply_clear_update::<VecLinearBook>(c, "vec_linear");

    bench_insert_best_bid::<BTreeBook>(c, "btree");
    bench_insert_best_bid::<VecBook>(c, "vec");
    bench_insert_best_bid::<VecLinearBook>(c, "vec_linear");

    bench_insert_best_ask::<BTreeBook>(c, "btree");
    bench_insert_best_ask::<VecBook>(c, "vec");
    bench_insert_best_ask::<VecLinearBook>(c, "vec_linear");

    bench_insert_worst_bid::<BTreeBook>(c, "btree");
    bench_insert_worst_bid::<VecBook>(c, "vec");
    bench_insert_worst_bid::<VecLinearBook>(c, "vec_linear");

    bench_insert_worst_ask::<BTreeBook>(c, "btree");
    bench_insert_worst_ask::<VecBook>(c, "vec");
    bench_insert_worst_ask::<VecLinearBook>(c, "vec_linear");

    bench_best_bid::<BTreeBook>(c, "btree");
    bench_best_bid::<VecBook>(c, "vec");
    bench_best_bid::<VecLinearBook>(c, "vec_linear");

    bench_best_ask::<BTreeBook>(c, "btree");
    bench_best_ask::<VecBook>(c, "vec");
    bench_best_ask::<VecLinearBook>(c, "vec_linear");
}

criterion_group!(benches, run_benches,);
criterion_main!(benches);
