# `blood-decimal` — Agent & Contributor Guide

Exact 96-bit signed fixed-point `Decimal` arithmetic (`caps: []`, 6 rounding modes, zero floats). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_decimal.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `decimal.blood` — Core `Decimal` type, scale alignment, rounding modes, comparisons
- `arith.blood` — Checked add/sub/mul/div with explicit overflow and rounding control
- `codec.blood` — Strict string parser and canonical decimal formatter
- `decimal_tests.blood / bench_tests.blood` — Boundary, rounding, fuzz, and benchmark suites

## 3. Hard Invariants
- Strict `caps: []` and zero IEEE-754 floats.
- Every rounding mode (`HalfEven`, `HalfUp`, `Floor`, `Ceil`, `Trunc`, `HalfAwayFromZero`) must remain exact across scale boundaries.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
