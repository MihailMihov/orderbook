use criterion::{
    BatchSize, BenchmarkGroup, BenchmarkId, Criterion, criterion_group, criterion_main,
    measurement::{Measurement, WallTime},
};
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

fn bench_from_snapshot<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);

    for &book_size in &[500, 5_000, 50_000] {
        let snapshot = gen_snapshot(book_size, best_bid, best_ask);

        group.bench_function(BenchmarkId::new(book_type, book_size), |b| {
            b.iter_batched(
                || snapshot.clone(),
                |snapshot| black_box(B::from_snapshot(snapshot)),
                BatchSize::SmallInput,
            )
        });
    }
}

fn bench_apply_update<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);

    for &update_size in &[1, 5, 20, 100, 500] {
        let update = gen_nonzero_update(update_size, best_bid, best_ask);

        group.bench_function(BenchmarkId::new(book_type, update_size), |b| {
            b.iter_batched(
                || (B::from_snapshot(snapshot.clone()), update.clone()),
                |(mut book, update)| book.apply_update(black_box(update)),
                BatchSize::SmallInput,
            )
        });
    }
}

fn bench_insert_best_bid<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());
    let update = DepthUpdate {
        bids: vec![Level {
            price: book.best_bid().unwrap().price + dec!(1),
            quantity: dec!(1),
        }],
        asks: vec![],
    };

    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });
}

fn bench_insert_best_ask<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());
    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: book.best_ask().unwrap().price - dec!(1),
            quantity: dec!(1),
        }],
    };

    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });
}

fn bench_clear_best_bid<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());
    let update = DepthUpdate {
        bids: vec![Level {
            price: book.best_bid().unwrap().price,
            quantity: dec!(0),
        }],
        asks: vec![],
    };

    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });
}

fn bench_clear_best_ask<B: OrderBook, M: Measurement>(
    group: &mut BenchmarkGroup<M>,
    book_type: &str,
) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());
    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: book.best_ask().unwrap().price,
            quantity: dec!(1),
        }],
    };

    group.bench_function(book_type, |b| {
        b.iter_batched(
            || (book.clone(), update.clone()),
            |(mut book, update)| book.apply_update(black_box(update)),
            BatchSize::SmallInput,
        )
    });
}

fn bench_best_bid<B: OrderBook, M: Measurement>(group: &mut BenchmarkGroup<M>, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());

    group.bench_function(book_type, |b| b.iter(|| black_box(book.best_bid())));
}

fn bench_best_ask<B: OrderBook, M: Measurement>(group: &mut BenchmarkGroup<M>, book_type: &str) {
    let best_bid = dec!(100_000);
    let best_ask = dec!(200_000);
    let snapshot = gen_snapshot(5_000, best_bid, best_ask);
    let book = B::from_snapshot(snapshot.clone());

    group.bench_function(book_type, |b| b.iter(|| black_box(book.best_ask())));
}

macro_rules! run_benches_for_all_impls {
    ($c:expr, $($bench_fn:ident),+) => {
        $(
            {
                let mut group = $c.benchmark_group(stringify!($bench_fn));
                $bench_fn::<BTreeBook, WallTime>(&mut group, "btree");
                $bench_fn::<VecBook, WallTime>(&mut group, "vec");
                $bench_fn::<VecLinearBook, WallTime>(&mut group, "vec_linear");
                group.finish();
            }
        )+
    };
}

fn run_benches(c: &mut Criterion) {
    run_benches_for_all_impls!(
        c,
        bench_from_snapshot,
        bench_apply_update,
        bench_insert_best_bid,
        bench_insert_best_ask,
        bench_clear_best_bid,
        bench_clear_best_ask,
        bench_best_bid,
        bench_best_ask
    );
}

criterion_group!(benches, run_benches);
criterion_main!(benches);
