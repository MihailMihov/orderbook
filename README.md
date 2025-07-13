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
    fn best_bid(&self) -> Option<&Level>;
    fn best_ask(&self) -> Option<&Level>;
}
```
`DepthSnapshot` and `DepthUpdate` are sub-types, including only the `bids` and
`asks` fields, of the responses returned by the Binance Depth REST API and the
Binance WebSockets Diff. Depth Stream respectively. All validation of
timestamps and handling of missed updates is done by the `binance` crate and
the order book isn't concerned with any time information, in order to be kept
as minimal as possible.

The currently available implementations are:
- `BTreeBook`, based on `std::collections::BTreeSet`, which naturally supports
  an ordering of the bid/ask levels. It is a very stable and predictable
  implementation, because reads/inserts/updates/removals are all bounded by
  `O(logn)`. In practice however node-based containers do not perform well in
  any low-latency applications, because they have very poor cache locality.
- `VecBook`, based on `std::Vec`, where bids/asks are stored in order of worst
  to best, and searching is done using binary search (in `O(logn)` time).
  Because in practice most reads/updates/inserts happen around the middle of
  the book (best bid/best ask) having the best levels at the end means that
  inserts/removals require `O(n)` complexity, because all remaining levels need
  to be shifted, but given the assumption that most updates are around the best
  levels, this can be overlooked, to some extent.
- `VecLinearBook`, which is just like `VecBook`, but instead of using binary
  search it uses a simple linear search, because binary search also has quite
  poor cache locality and branch predictors really struggle with binary
  search's branching instructions. In addition modern SIMD instructions make
  linear searching quite fast.

## Binance

## Capture

## Benchmarks

## Tests

## References

## Further work
