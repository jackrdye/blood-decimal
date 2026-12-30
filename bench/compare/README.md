# `blood-decimal` — Cross-Language Comparison Harness

Reproducible, offline apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`, stdlib `u128`)** and **Python `3.12.11` (stdlib `decimal.Decimal`)** on the exact same machine and exact same fixed-point decimal workloads.

## How to Reproduce

Zero external Cargo crates or Python packages are required:

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload | Exact Checksum | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, stdlib `u128`) | Python `3.12.11` (`decimal.Decimal`) | Honest Takeaway |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **`parse_format_100`** *(100 parse + canonical format roundtrips across prices, negative rates, scientific notation, and 96-bit boundaries)* | `1890` | **4.88 µs** *(4,884.4 ns, p95 5,002.8 ns, 1.8 MiB RSS)* | **4.42 µs** *(4,415.1 ns, p95 4,464.4 ns)* | 20.77 µs *(20,773.2 ns)* | Rust is **1.11x faster** than Blood; Blood is **4.25x faster** than Python `decimal.Decimal`. |
| **`mul_div_100`** *(100 chained exact `mul` + `div(28 sig digits, HalfEven)` + `round_dp(2, HalfEven)` + `add` pricing steps)* | `8637383` *(quot FNV-1a `0x272ea58f2bdcffa8`)* | **10.32 µs** *(10,317.0 ns, p95 11,538.0 ns, 1.7 MiB RSS)* | **14.91 µs** *(14,908.9 ns, p95 15,159.6 ns)* | 25.89 µs *(25,893.3 ns)* | Blood is **1.45x faster** than the Rust stdlib `u128` baseline and **2.51x faster** than Python's C `_decimal`. |

## Fairness & Caveats

- **Exact algorithmic & output parity:** All three implementations execute the exact same 100-iteration parse/format (`len(s) + rep`) and `mul -> div -> round_dp(2, HalfEven) -> add(total, rounded) -> add(price, step_inc)` loops with zero extra mantissa reconstruction inside the timed loops. Before timing starts (and in `decimal_tests.blood`), all three verify character-for-character equality on all 10 formatted strings (`checksum = 1890`) and assert the exact same 64-bit FNV-1a digest (`0x272ea58f2bdcffa8`) over all 100 intermediate 28-significant-digit quotients as well as the exact final cents total (`8637383`).
- **Why Blood beats the Rust stdlib `u128` baseline on `mul_div_100` (important):** The zero-dependency Rust baseline (`decimal_bench.rs`) uses compiler-builtin `u128` `/` and `%` directly inside the decimal division and rounding loops, which lower to software `__udivti3` calls on ARM64 even when values fit in 64 bits. By contrast, `blood_decimal` stores `(lo: u64, hi: u32)` with explicit 64-bit hardware-division fast paths (`u96_div_u64_small`, `u96_mul10_div_rem`, `u192_div_rem_u96`). A production Rust crate with specialized 96-bit limb division (such as `rust_decimal`) would close or reverse that 1.45x gap.
- **Production path vs. baseline:** `blood_decimal` runs its full checked production APIs (including 192-bit overflow checks and full 6-mode rounding dispatch) on every call, whereas `decimal_bench.rs` implements only the `HalfEven` subset exercised by these two workloads.
- **Python `decimal.Decimal` caveat:** CPython 3.12's `decimal` module is backed by C `libmpdec` (`_decimal`), which supports arbitrary-precision contexts rather than fixed 96-bit stack structs, adding Python object allocation and context-dispatch overhead per operation.
- Timings are single-threaded in-memory measurements and vary with CPU model, thermal state, and background load.
