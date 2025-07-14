# Benchmarks

## Table of Contents

- [Overview](#overview)
- [Benchmark Results](#benchmark-results)
    - [bench_from_snapshot](#bench_from_snapshot)
    - [bench_apply_update](#bench_apply_update)
    - [bench_insert_best_bid](#bench_insert_best_bid)
    - [bench_insert_best_ask](#bench_insert_best_ask)
    - [bench_clear_best_bid](#bench_clear_best_bid)
    - [bench_clear_best_ask](#bench_clear_best_ask)
    - [bench_best_bid](#bench_best_bid)
    - [bench_best_ask](#bench_best_ask)

## Overview

This is a benchmark comparison report of the different storage backends in the
`orderbook` crate. In most benchmarks an order book with 5'000 orders on each
side is used, as that is the depth limit of Binance's snapshot API and the size
grows very slowly as the mid price moves. It might be good to run the order
book for a few days and see how big it usally grows and consider adding
benchmarks with a size like 50'000, but in order to keep the bench suite fast,
for now only 5'000 is used.

## Benchmark Results

### bench_from_snapshot

This benchmark measures the time taken to create a new order book from a
snapshot with 500, 5'000 or 50'000 orders on each side.

|             | `btree`                   | `vec`                            | `vec_linear`                      |
|:------------|:--------------------------|:---------------------------------|:--------------------------------- |
| **`500`**   | `12.38 us` (✅ **1.00x**)  | `4.24 us` (🚀 **2.92x faster**)   | `4.24 us` (🚀 **2.92x faster**)    |
| **`5000`**  | `109.03 us` (✅ **1.00x**) | `42.84 us` (🚀 **2.55x faster**)  | `42.82 us` (🚀 **2.55x faster**)   |
| **`50000`** | `1.16 ms` (✅ **1.00x**)   | `432.23 us` (🚀 **2.69x faster**) | `432.30 us` (🚀 **2.69x faster**)  |

### bench_apply_update

This benchmark measures the time taken to apply an update to an already
existing order book with 5'000 orders on each side. The benchmarked update
sizes are with 1, 5, 20, 100 or 500 orders on both the bid and ask sides.

|           | `btree`                  | `vec`                            | `vec_linear`                      |
|:----------|:-------------------------|:---------------------------------|:--------------------------------- |
| **`1`**   | `34.70 us` (✅ **1.00x**) | `23.75 us` (✅ **1.46x faster**)  | `16.14 us` (🚀 **2.15x faster**)   |
| **`5`**   | `35.70 us` (✅ **1.00x**) | `30.88 us` (✅ **1.16x faster**)  | `16.27 us` (🚀 **2.19x faster**)   |
| **`20`**  | `36.43 us` (✅ **1.00x**) | `51.60 us` (❌ *1.42x slower*)    | `17.48 us` (🚀 **2.08x faster**)   |
| **`100`** | `43.62 us` (✅ **1.00x**) | `173.70 us` (❌ *3.98x slower*)   | `46.48 us` (✅ **1.07x slower**)   |
| **`500`** | `87.99 us` (✅ **1.00x**) | `781.20 us` (❌ *8.88x slower*)   | `762.68 us` (❌ *8.67x slower*)    |

### bench_insert_best_bid

This benchmark measures the time taken to insert a new best bid into an already
existing order book with 5'000 orders on each side.

|        | `btree`                  | `vec`                          | `vec_linear`                        |
|:-------|:-------------------------|:-------------------------------|:----------------------------------- |
|        | `30.54 us` (✅ **1.00x**) | `4.27 us` (🚀 **7.15x faster**) | `112.47 ns` (🚀 **271.54x faster**)  |

### bench_insert_best_ask

This benchmark measures the time taken to insert a new best ask into an already
existing order book with 5'000 orders on each side. It should be the same as
bench_insert_best_bid, unless different storage backends are used for the
different sides.

|        | `btree`                  | `vec`                          | `vec_linear`                        |
|:-------|:-------------------------|:-------------------------------|:----------------------------------- |
|        | `32.70 us` (✅ **1.00x**) | `5.28 us` (🚀 **6.19x faster**) | `112.08 ns` (🚀 **291.72x faster**)  |

### bench_clear_best_bid

This benchmark measures the time taken to clear the best bid from an already
existing order book with 5'000 orders on each side.

|        | `btree`                  | `vec`                             | `vec_linear`                        |
|:-------|:-------------------------|:----------------------------------|:----------------------------------- |
|        | `21.83 us` (✅ **1.00x**) | `226.74 ns` (🚀 **96.26x faster**) | `114.93 ns` (🚀 **189.90x faster**)  |

### bench_clear_best_ask

This benchmark measures the time taken to clear the best ask from an already
existing order book with 5'000 orders on each side. It should be the same as
bench_clear_best_bid, unless different storage backends are used for the
different sides.

|        | `btree`                  | `vec`                              | `vec_linear`                        |
|:-------|:-------------------------|:-----------------------------------|:----------------------------------- |
|        | `23.58 us` (✅ **1.00x**) | `224.60 ns` (🚀 **104.98x faster**) | `117.68 ns` (🚀 **200.36x faster**)  |

### bench_best_bid

This benchmark measures the time taken to retrieve the best bid from an already
existing order book with 5'000 orders on each side.

|        | `btree`                 | `vec`                          | `vec_linear`                    |
|:-------|:------------------------|:-------------------------------|:------------------------------- |
|        | `1.20 ns` (✅ **1.00x**) | `0.47 ns` (🚀 **2.54x faster**) | `0.47 ns` (🚀 **2.54x faster**)  |

### bench_best_ask

This benchmark measures the time taken to retrieve the best ask from an already
existing order book with 5'000 orders on each side. It should be the same as
bench_best_bid, unless different storage backends are used for the different
sides.

|        | `btree`                 | `vec`                          | `vec_linear`                    |
|:-------|:------------------------|:-------------------------------|:------------------------------- |
|        | `1.24 ns` (✅ **1.00x**) | `0.47 ns` (🚀 **2.61x faster**) | `0.47 ns` (🚀 **2.61x faster**)  |

---
Made with [criterion-table](https://github.com/nu11ptr/criterion-table)

