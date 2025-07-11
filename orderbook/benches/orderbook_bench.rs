use std::{fs::File, hint::black_box, io::BufReader};

use criterion::{Criterion, criterion_group, criterion_main};

use orderbook::{btree::BTreeBook, vec::VecBook};
use types::{binance::BinanceDepthMessage, book::{DepthSnapshot, DepthUpdate}};

fn load_benchmark_data() -> (DepthSnapshot, Vec<DepthUpdate>) {
    let file = File::open("../capture.json")
        .expect("Failed to open capture.json data file");
    let reader = BufReader::new(file);

    let messages: Vec<BinanceDepthMessage> =
        serde_json::Deserializer::from_reader(reader)
            .into_iter::<BinanceDepthMessage>()
            .map(|result| result.expect("Failed to deserialize JSON message"))
            .collect();

    let mut snapshot = None;
    if let Some(BinanceDepthMessage::Reset(s)) = messages.get(0) {
        snapshot = Some(s.clone());
    }

    let updates: Vec<DepthUpdate> = messages
        .into_iter()
        .skip(1)
        .filter_map(|msg| match msg {
            BinanceDepthMessage::Delta(update) => Some(update.into()),
            _ => None,
        })
        .collect();

    (
        snapshot.expect("No snapshot found in benchmark file").into(),
        updates
    )
}

fn benchmark_btree_real_data(c: &mut Criterion) {
    let (initial_snapshot, updates) = load_benchmark_data();

    c.bench_function("benchmark_btree_real_data", |b| {
        b.iter_with_setup(
            || (BTreeBook::from_snapshot(initial_snapshot.clone()), updates.clone()),
            |(mut book, updates)| {
                for update in updates {
                    book.apply_update(black_box(update));
                }
            }
        );
    });
}

fn benchmark_vec_real_data(c: &mut Criterion) {
    let (initial_snapshot, updates) = load_benchmark_data();

    c.bench_function("benchmark_vec_real_data", |b| {
        b.iter_with_setup(
            || (VecBook::from_snapshot(initial_snapshot.clone()), updates.clone()),
            |(mut book, updates)| {
                for update in updates {
                    book.apply_update(black_box(update));
                }
            }
        );
    });
}

criterion_group!(
    benches,
    benchmark_vec_real_data,
    benchmark_btree_real_data,
);
criterion_main!(benches);
