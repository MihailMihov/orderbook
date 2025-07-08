use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use orderbook::book::OrderBook;
use orderbook::model::{DepthUpdate, Order};

use rust_decimal_macros::dec;

fn benchmark_orderbook_update(c: &mut Criterion) {
    let mut order_book = OrderBook::default();
    let update = DepthUpdate {
        first_update_id: 0,
        last_update_id: 0,
        bids: vec![Order(dec!(100000), dec!(5.2))],
        asks: vec![Order(dec!(100010), dec!(0.0))],
    };

    c.bench_function("orderbook_update", |b| {
        b.iter(|| {
            order_book.apply_update(black_box(&update));
        })
    });
}

criterion_group!(benches, benchmark_orderbook_update);
criterion_main!(benches);
