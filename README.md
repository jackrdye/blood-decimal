<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-decimal — Exact 96-bit signed fixed-point Decimal arithmetic (6 rounding modes, zero floats)" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>Exact 96-bit signed fixed-point Decimal arithmetic (6 rounding modes, zero floats).</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-91.74%25-238636?style=flat-square" alt="Mutation kill rate 91.74%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#worked-demo-exact-rounding--minor-units-conversion-on-12345">Demo</a> ·
  <a href="#install">Quickstart</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/jackrdye?tab=repositories">All Blood Tools</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Worked Demo: Exact Rounding & Minor-Units Conversion on `12.345`

Every rounding mode uses single-step exact multi-limb integer rounding (matching Python `decimal.Decimal` across ties, negative signs, and multi-digit drops) and converts directly to integer minor units for ledgers and FX:

| Input | `dp` | `RoundingMode` | `round_dp` | `to_minor_units` |
| :--- | :---: | :--- | ---: | ---: |
| `"12.345"` | `2` | `HalfEven` *(banker's)* | `"12.34"` | `1234` |
| `"12.345"` | `2` | `HalfUp` *(away from 0)* | `"12.35"` | `1235` |
| `"12.345"` | `2` | `Floor` *(toward −∞)* | `"12.34"` | `1234` |
| `"12.345"` | `2` | `Ceil` *(toward +∞)* | `"12.35"` | `1235` |
| `"-12.345"` | `2` | `HalfEven` | `"-12.34"` | `-1234` |
| `"-12.345"` | `2` | `HalfUp` | `"-12.35"` | `-1235` |
| `"-12.345"` | `2` | `Floor` | `"-12.35"` | `-1235` |
| `"-12.345"` | `2` | `Ceil` | `"-12.34"` | `-1234` |

## Install

```sh
blood pkg add github:jackrdye/blood-decimal@v0.1.0 --name blood_decimal
```

Or pin directly in `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_decimal"
        source: .Git {
            url: "https://github.com/jackrdye/blood-decimal"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_decimal
```

## Quick Example

```blood
namespace demo

pub fn calculate_invoice_cents(
    unit_price_raw: str,
    qty_raw: str,
    tax_rate_raw: str,
) -> i64 fails { blood_decimal.Error } {
    let unit_price: blood_decimal.Decimal = blood_decimal.parse(unit_price_raw)?
    let qty: blood_decimal.Decimal = blood_decimal.parse(qty_raw)?
    let tax_rate: blood_decimal.Decimal = blood_decimal.parse(tax_rate_raw)?

    let subtotal: blood_decimal.Decimal = blood_decimal.checked_mul(unit_price, qty)?
    let tax: blood_decimal.Decimal = blood_decimal.checked_mul(subtotal, tax_rate)?
    let total: blood_decimal.Decimal = blood_decimal.checked_add(subtotal, tax)?
    let rounded: blood_decimal.Decimal = blood_decimal.round_dp(
        total,
        2u8,
        blood_decimal.RoundingMode.HalfEven,
    )?
    blood_decimal.to_minor_units(rounded, 2u8, blood_decimal.RoundingMode.HalfEven)?
}
```

> Star `blood-decimal` to keep exact 96-bit fixed-point arithmetic and 6-mode banker's rounding in your Blood toolkit.

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test/fuzz; baseline mutants/benches `0.0.26`, `macos-arm64`) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production host `needs {}` · zero floating-point operations |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint · 14/14 VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (1,558 cases, 55 corpus, **1,129 edges** observed) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **91.74%** (**222/242** viable killed, **20** zero/fast-path survivors, **0 unviable**, 0 timeouts) |
| **Native `-O3` Speed** | `bench_parse_format_100`: **4.88 µs/iter** (~49 ns/roundtrip, **4.25x** faster than Python `Decimal`) · `bench_mul_div_100`: **10.32 µs/iter** (~103 ns/chained op, **1.45x** faster than Rust stdlib `u128` baseline, **2.51x** faster than Python `Decimal`) |

## Features (`v0.1.0`)

- **Exact 96-Bit Signed Representation (`decimal.blood`):**
  - `Decimal { lo: u64, hi: u32, scale: u8, negative: bool }` with `@derive(Copy, Eq, Hash)`, maximum mantissa `2^96 - 1 = 79_228_162_514_264_337_593_543_950_335`, exact scale `0..=28` (`MAX_SCALE = 28`), and canonical zero normalization (`mantissa == 0 => negative == false`, so `-0` and `-0.00` never carry a negative sign).
  - Constants & constructors: `ZERO`, `ONE`, `NEG_ONE`, `MAX`, `MIN`, `Decimal.from_i64` (including `std.i64.MIN` without overflow), `Decimal.from_u64`, `Decimal.from_i64_with_scale`, and `Decimal.from_parts`.
  - Accessors & predicates: `is_zero`, `is_negative`, `is_positive`, `scale`, `abs`, `neg`, `signum`, `normalize` (strips trailing fractional zeros), `rescale(target_scale, rounding)` (overflow-checked scaling up or exact single-rounding scaling down), and `round_dp(d, dp, mode)` for currency/precision rounding (e.g. `dp = 2` for USD/EUR, `dp = 0` for JPY).
- **Six Exact Rounding Modes (`RoundingMode`):**
  - `HalfEven` (Banker's rounding), `HalfUp` (ties away from zero), `HalfDown` (ties toward zero), `Floor` (toward `-infinity`), `Ceil` (toward `+infinity`), and `Truncate` (toward `0`) — verified against Python `decimal.Decimal` across positive/negative midpoint ties, near-ties, and multi-digit single-rounding traps (e.g. `1.445 -> 1.4`).
- **Exact Multi-Limb Checked Arithmetic (`arith.blood`):**
  - `cmp(a, b) -> Ordering`: exact cross-scale numerical comparison (`1.0 == 1.00`) without overflow.
  - `checked_add(a, b)` & `checked_sub(a, b)`: exact scale-aligned arithmetic with 192-bit trailing-zero stripping (so `MAX + 0.00 == MAX`) and deterministic `Error.Overflow` rather than silent precision loss; `add_round(a, b, mode)` & `sub_round(a, b, mode)` when explicit fractional rounding is desired.
  - `checked_mul(a, b)` (`HalfEven`) & `mul_round(a, b, mode)`: exact 192-bit intermediate product with single-rounding scale reduction when `scale_a + scale_b > 28` or mantissa exceeds 96 bits, failing `Error.Overflow` if the integer part exceeds `MAX`.
  - `checked_div(a, b, mode)`: exact long division up to 28 fractional digits with single rounding at the final digit and `Error.DivisionByZero` protection.
  - `checked_rem(a, b)`: exact remainder satisfying `a == trunc(a / b) * b + rem` across arbitrary scales with zero overflow.
  - `min(a, b)`, `max(a, b)`, `clamp(d, lo, hi)`.
- **Strict Parsing, Canonical Formatting & Minor-Unit Interop (`codec.blood`):**
  - `parse(s: str) -> Decimal fails { Error }`: accepts optional leading `+`/`-`, ASCII digits with optional `.`, and optional scientific notation (`e`/`E` with signed integer exponent) with O(len(s)) bounded-exponent DoS protection (`1e999999999` / `1e-999999999` fail `Error.Overflow` immediately). Rejects empty strings, whitespace, underscores, `NaN`, `inf`, and trailing garbage (`Error.InvalidFormat`); normalizes `-0.00` to non-negative zero while preserving scale (`0..=28`).
  - `format(d: Decimal) -> str` and `std.Show` implementation producing exact canonical base-10 text.
  - `to_minor_units(d, dp, mode) -> i64 fails { Error }` and `from_minor_units(minor: i64, dp: u8) -> Decimal fails { Error }` for seamless interoperability with integer minor-unit ledgers, FX engines, and billing systems.

## Verification & Benchmarks

Verified on Apple Silicon (`Apple M4 Max`, `macos-arm64`, Blood `0.0.26 #26b18274`; benchmark timings vary with CPU model and machine load):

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

| Benchmark | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, stdlib `u128`) | Python `3.12.11` (`decimal.Decimal`) | Peak RSS (Blood) | Notes |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `blood_decimal.bench_parse_format_100` | **4,884.4 ns/iter** *(p95 5,002.8 ns)* | **4,415.1 ns/iter** *(p95 4,464.4 ns)* | 20,773.2 ns/iter | 1.8 MiB | 100 parse + format roundtrips across prices, scientific notation & 96-bit boundaries (checksum `1890`) |
| `blood_decimal.bench_mul_div_100` | **10,317.0 ns/iter** *(p95 11,538.0 ns)* | **14,908.9 ns/iter** *(p95 15,159.6 ns)* | 25,893.3 ns/iter | 1.7 MiB | 100 chained `mul` + `div(28 sig digits, HalfEven)` + `round_dp(2)` + `add` steps (checksum `8637383`, intermediate `quot_fnv64=0x272ea58f2bdcffa8`) |

See [bench/compare/README.md](bench/compare/README.md) for methodology, reproducibility instructions, and full caveats (including why the zero-dependency Rust `u128` baseline incurs software `__udivti3` division overhead compared to `blood_decimal`'s 64-bit limb fast paths).

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
