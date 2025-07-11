use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use orderbook::{btree::BTreeBook, vec::VecBook};
use types::{Level, book::DepthUpdate};

use rust_decimal_macros::dec;

fn benchmark_orderbook_btree_update(c: &mut Criterion) {
    let order_book = BTreeBook::new();
    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100000),
            quantity: dec!(5.2),
        }],
        asks: vec![Level {
            price: dec!(100010),
            quantity: dec!(0.0),
        }],
    };

    c.bench_function("orderbook_btree_update", |b| {
        b.iter_with_setup(
        || (order_book.clone(), update.clone()),
        |(mut book, update)| book.apply_update(black_box(update)));
    });
}

fn benchmark_orderbook_vec_update(c: &mut Criterion) {
    let order_book = VecBook::new();
    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100000),
            quantity: dec!(5.2),
        }],
        asks: vec![Level {
            price: dec!(100010),
            quantity: dec!(0.0),
        }],
    };

    c.bench_function("orderbook_vec_update", |b| {
        b.iter_with_setup(
        || (order_book.clone(), update.clone()),
        |(mut book, update)| book.apply_update(black_box(update)));
    });
}

criterion_group!(
    benches,
    benchmark_orderbook_btree_update,
    benchmark_orderbook_vec_update
);
criterion_main!(benches);
