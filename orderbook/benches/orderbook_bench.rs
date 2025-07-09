use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use orderbook::btree::BTreeBook;
use types::{Level, book::DepthUpdate};

use rust_decimal_macros::dec;

fn benchmark_orderbook_update(c: &mut Criterion) {
    let mut order_book = BTreeBook::new();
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

    c.bench_function("orderbook_update", |b| {
        b.iter(|| {
            order_book.apply_update(black_box(update.clone()));
        })
    });
}

criterion_group!(benches, benchmark_orderbook_update);
criterion_main!(benches);
