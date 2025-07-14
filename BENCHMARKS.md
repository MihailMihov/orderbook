# Benchmarks

## Table of Contents

- [Benchmark Results](#benchmark-results)
    - [bench_from_snapshot](#bench_from_snapshot)
    - [bench_apply_update](#bench_apply_update)
    - [bench_insert_best_bid](#bench_insert_best_bid)
    - [bench_insert_best_ask](#bench_insert_best_ask)
    - [bench_clear_best_bid](#bench_clear_best_bid)
    - [bench_clear_best_ask](#bench_clear_best_ask)
    - [bench_best_bid](#bench_best_bid)
    - [bench_best_ask](#bench_best_ask)

## Benchmark Results

### bench_from_snapshot

|             | `btree`                   | `vec`                            | `vec_linear`                      |
|:------------|:--------------------------|:---------------------------------|:--------------------------------- |
| **`500`**   | `12.35 us` (✅ **1.00x**)  | `4.29 us` (🚀 **2.88x faster**)   | `4.52 us` (🚀 **2.73x faster**)    |
| **`5000`**  | `114.65 us` (✅ **1.00x**) | `43.11 us` (🚀 **2.66x faster**)  | `44.16 us` (🚀 **2.60x faster**)   |
| **`50000`** | `1.17 ms` (✅ **1.00x**)   | `434.61 us` (🚀 **2.68x faster**) | `462.51 us` (🚀 **2.52x faster**)  |

### bench_apply_update

|           | `btree`                  | `vec`                            | `vec_linear`                      |
|:----------|:-------------------------|:---------------------------------|:--------------------------------- |
| **`1`**   | `36.86 us` (✅ **1.00x**) | `26.54 us` (✅ **1.39x faster**)  | `17.10 us` (🚀 **2.16x faster**)   |
| **`5`**   | `37.06 us` (✅ **1.00x**) | `30.20 us` (✅ **1.23x faster**)  | `16.72 us` (🚀 **2.22x faster**)   |
| **`20`**  | `39.29 us` (✅ **1.00x**) | `52.51 us` (❌ *1.34x slower*)    | `20.27 us` (🚀 **1.94x faster**)   |
| **`100`** | `50.40 us` (✅ **1.00x**) | `173.36 us` (❌ *3.44x slower*)   | `49.98 us` (✅ **1.01x faster**)   |
| **`500`** | `91.05 us` (✅ **1.00x**) | `788.72 us` (❌ *8.66x slower*)   | `770.09 us` (❌ *8.46x slower*)    |

### bench_insert_best_bid

|        | `btree`                  | `vec`                          | `vec_linear`                        |
|:-------|:-------------------------|:-------------------------------|:----------------------------------- |
|        | `32.10 us` (✅ **1.00x**) | `4.02 us` (🚀 **7.98x faster**) | `116.45 ns` (🚀 **275.63x faster**)  |

### bench_insert_best_ask

|        | `btree`                  | `vec`                           | `vec_linear`                     |
|:-------|:-------------------------|:--------------------------------|:-------------------------------- |
|        | `41.97 us` (✅ **1.00x**) | `10.52 us` (🚀 **3.99x faster**) | `3.01 us` (🚀 **13.93x faster**)  |

### bench_clear_best_bid

|        | `btree`                  | `vec`                          | `vec_linear`                    |
|:-------|:-------------------------|:-------------------------------|:------------------------------- |
|        | `23.61 us` (✅ **1.00x**) | `5.47 us` (🚀 **4.32x faster**) | `5.31 us` (🚀 **4.45x faster**)  |

### bench_clear_best_ask

|        | `btree`                  | `vec`                          | `vec_linear`                    |
|:-------|:-------------------------|:-------------------------------|:------------------------------- |
|        | `26.28 us` (✅ **1.00x**) | `5.41 us` (🚀 **4.86x faster**) | `5.33 us` (🚀 **4.93x faster**)  |

### bench_best_bid

|        | `btree`                 | `vec`                          | `vec_linear`                    |
|:-------|:------------------------|:-------------------------------|:------------------------------- |
|        | `1.21 ns` (✅ **1.00x**) | `0.47 ns` (🚀 **2.56x faster**) | `0.47 ns` (🚀 **2.56x faster**)  |

### bench_best_ask

|        | `btree`                 | `vec`                          | `vec_linear`                    |
|:-------|:------------------------|:-------------------------------|:------------------------------- |
|        | `1.21 ns` (✅ **1.00x**) | `0.47 ns` (🚀 **2.56x faster**) | `0.47 ns` (🚀 **2.56x faster**)  |

---
Made with [criterion-table](https://github.com/nu11ptr/criterion-table)

