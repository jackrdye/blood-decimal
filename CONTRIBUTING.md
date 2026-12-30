# Contributing to `blood-decimal`

Contributions, bug reports, differential test vectors, and performance improvements are welcome.

## Design Principles

1. **Zero ambient capabilities (`caps: []`):** `package.blood` must declare `caps: []`, and all production modules (`decimal.blood`, `arith.blood`, `codec.blood`) must require zero `needs {}` host services.
2. **Zero floating-point operations:** All scaling, rounding, arithmetic, parsing, and formatting must run strictly on exact multi-limb integer arithmetic with explicit overflow/underflow checks.
3. **Canonical zero invariant:** Zero values must never carry `negative = true` (`-0` and `-0.00` normalize to `negative = false`).
4. **Differential verification:** Arithmetic and rounding changes should be cross-checked against Python's `decimal.Decimal` reference implementation across all six rounding modes.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
./bench/compare/run.sh
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
