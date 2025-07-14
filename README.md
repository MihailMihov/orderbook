fast-orderbook
---
`fast-orderbook` is a high-performance and low-latency level-by-level order
book implementation in Rust. The main part of the project are the multiple
implementations of the order book storage and the supporting benchmarks and
comparisions. It also includes a `binance` crate, which implements Binance's
algorithm for initializing, receiving and recovering a local order book using
their REST API + WebSocket Streams.

### Quick links

* [Quick start](#quick-start)
* [Configuration](#configuration)
* [Storage](#storage)
* [Binance](#binance)
* [Capture](#capture)
* [Benchmarks](#benchmarks)
* [Tests](#tests)
* [References](#references)
* [Further work](#further-work)

## Quick start

The order book can be run with `cargo run -- --symbol <symbol>`, where
`<symbol>` is something like `"BTCUSDT"`, without the quotes. This does not
produce any output, unless the `RUST_LOG` environment variable is set to
`"INFO"`, `"DEBUG"` or something more verbose, which can be done like
`RUST_LOG=debug cargo run -- --symbol BTCUSDT`. `cargo run -- --help` will
print how the binary should be used.

Currently there is no support for running more than one symbol, but running
multiple instances of the order book is possible. Care must be taken to not get
banned by the Binance API.

## Configuration

Configuration is done entirely by the command line parameters and the
`RUST_LOG` environment variable for logging level. The Binance REST API URL and
the WebSocket Streams URL are set in the source code in `binance/src/api.rs`
and `binance/src/ws.rs` respectively and can be changed to point to any API
compatible with the Binance specification.

## Storage

The storage of the order book is implemented in the `orderbook` crate and all storage implementations conform to the `OrderBook` trait:
```rust
pub trait OrderBook: Clone {
    fn from_snapshot(snapshot: DepthSnapshot) -> Self;
    fn apply_update(&mut self, update: DepthUpdate);
    fn get_bid_level(&self, price: Price) -> Option<&impl LevelView>;
    fn get_ask_level(&self, price: Price) -> Option<&impl LevelView>;
    fn best_bid(&self) -> Option<&impl LevelView>;
    fn best_ask(&self) -> Option<&impl LevelView>;
    fn bids_len(&self) -> usize;
    fn asks_len(&self) -> usize;
}
```
`DepthSnapshot` and `DepthUpdate` are sub-types, including only the `bids` and
`asks` fields, of the responses returned by the Binance Depth REST API and the
Binance WebSockets Diff. Depth Stream respectively. All validation of
timestamps and handling of missed updates is done by the `binance` crate and
the order book isn't concerned with any time information, in order to be kept
as minimal as possible.
`LevelView` is a trait, which lets users get the price and quantity from the
returned level. Internally the order book uses different types for bid and ask
levels, so this trait unifies them.

The currently available storage implementations are:
- `BTreeBook`, based on `std::collections::BTreeSet`, which naturally supports
  an ordering of the bid/ask levels. It is a very stable and predictable
  implementation, because reads/inserts/updates/removals are all bounded by
  `O(logn)`. In practice however node-based containers do not perform well in
  any low-latency applications, because they have very poor cache locality.
- `VecBook`, based on `std::Vec`, where bids/asks are stored in order of worst
  to best, and searching is done using binary search (in `O(logn)` time).
  Updates, inserts and removals require `O(n)` complexity, but because in
  practice most reads/updates/inserts happen around the middle of the book
  (best bid/best ask) having the best levels at the end means that we can
  update, insert and remove around the end very fast.
- `VecLinearBook`, which is just like `VecBook`, but instead of using binary
  search it uses a simple linear search, because binary search also has quite
  poor cache locality and branch predictors really struggle with binary
  search's branching instructions. In addition modern SIMD instructions make
  linear searching quite fast.

## Binance

The `binance` crate is the part of the project that does networking and handles
the continuinty and recovery of the stream of messages received. It also
orchestrates the REST API and WebSocket Streams API to work together to give us
a correct local order book, by following Binance's official algorithm. The
public part of the crate is a single `depth_stream` function, which has the
following signature:
```rust
use types::binance::BinanceDepthMessage;
use futures_util::Stream;

pub async fn depth_stream(symbol: &str) -> Result<impl Stream<Iter = Result<BinanceDepthMessage>>>
```
The important type here is `types::binance::BinanceDepthMessage`, which can be
found in the `types` crate and specifies the messages of the returned stream:
```rust
pub struct BinanceDepthSnapshot {
    pub last_update_id: u64,
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

pub struct BinanceDepthUpdate {
    pub first_update_id: u64,
    pub last_update_id: u64,
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

pub enum BinanceDepthMessage {
    Reset(BinanceDepthSnapshot),
    Delta(BinanceDepthUpdate),
}
```
Upon initialization or recovery a depth snapshot should be fetched from the
REST API, while simultaneously buffering incoming depth updates from the web
socket stream. When a few certain conditions of the timestamps are met, a local
order book can be initialized and then updated with just the updates
(`BinanceDepthMessage::Delta`) from the web sockets. In case of a missed
update, the process needs to be restarted, where the stream would return a new
`BinanceDepthMessage::Reset`. The exact algorithm can be found
[here](https://developers.binance.com/docs/binance-spot-api-docs/web-socket-streams#how-to-manage-a-local-order-book-correctly)
in the Binance docs.

## Capture

The `capture` crate is a binary utility that can be used for recording the
market data from the stream of the `binance` crate. It requires the following
parameters:
- `--symbol` to specify for which symbol to capture data.
- `--output` to specify the output file name, where to store the JSON data
  received.
- `--count` to specify the count of depth updates to capture after the first
  usable snapshot is received.

## Benchmarks

Benchmarking is done for the different storage implementations in the
`orderbook` crate. They can be run with `cargo run bench --package orderbook`,
which uses the `bench` build profile defined in the root `Cargo.toml`.
Benchmarks rely on `criterion.rs`, which uses statistical method to detect
whether a change in performance is real or noise and it creates plots which can
be viewed by running `xdg-open target/criterion/report/index.html`.
Additionally `cargo-criterion` and `criterion-table` are used to generate
Markdown tables with the benchmark results. Those results can be viewed in
[BENCHMARKS.md](./BENCHMARKS.md).

## Tests

Testing is performed for the different storage implementations in the
`orderbook` crate. They can be run with `cargo test --package orderbook`.

## References

## Further work
