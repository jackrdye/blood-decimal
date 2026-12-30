#!/usr/bin/env python3
from decimal import Decimal, getcontext, ROUND_HALF_EVEN
import time

getcontext().prec = 28

INPUTS = [
    "12345.67",
    "-0.00004567",
    "999999999999.99",
    "1.085246000",
    "-1234567890.12345678",
    "0.00",
    "1.5e-6",
    "42000.50",
    "-7922816251426433.7593543950",
    "0.0000000000000000000000000001",
]

EXPECTED_FORMATS = [
    "12345.67",
    "-0.00004567",
    "999999999999.99",
    "1.085246000",
    "-1234567890.12345678",
    "0.00",
    "0.0000015",
    "42000.50",
    "-7922816251426433.7593543950",
    "0.0000000000000000000000000001",
]


def verify_parity() -> tuple[int, int]:
    # Verify exact formatted string parity on all 10 parse_format inputs.
    for raw, expected in zip(INPUTS, EXPECTED_FORMATS):
        got = f"{Decimal(raw):f}"
        assert got == expected, f"format mismatch for {raw}: {got!r} != {expected!r}"

    # Verify exact 28-significant-digit intermediate quotient parity on all 100 mul_div iterations
    # using an FNV-1a 64-bit digest over every formatted quotient string (identical to Blood & Rust).
    rate = Decimal("1.085246")
    divisor = Decimal("3.0")
    price = Decimal("2250.56")
    step_inc = Decimal("2.77")
    q2 = Decimal("0.01")
    total = Decimal("0.00")
    fnv = 0xCBF29CE484222325
    for _ in range(100):
        scaled = price * rate
        quot = scaled / divisor
        q_str = f"{quot:f}"
        for b in q_str.encode("ascii"):
            fnv ^= b
            fnv = (fnv * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
        rounded = quot.quantize(q2, rounding=ROUND_HALF_EVEN)
        total += rounded
        price += step_inc
    return int(total * 100), fnv


def run_parse_format_100() -> int:
    iter_sum = 0
    for rep in range(10):
        for raw in INPUTS:
            d = Decimal(raw)
            s = f"{d:f}"
            iter_sum += len(s) + rep
    return iter_sum


def run_mul_div_100() -> int:
    rate = Decimal("1.085246")
    divisor = Decimal("3.0")
    price = Decimal("2250.56")
    step_inc = Decimal("2.77")
    q2 = Decimal("0.01")
    total = Decimal("0.00")
    for _ in range(100):
        scaled = price * rate
        quot = scaled / divisor
        rounded = quot.quantize(q2, rounding=ROUND_HALF_EVEN)
        total += rounded
        price += step_inc
    return int(total * 100)


def bench(name: str, expected: int, fn) -> None:
    first = fn()
    assert first == expected, f"checksum mismatch for {name}: {first} != {expected}"
    for _ in range(20):
        fn()
    samples = []
    for _ in range(10):
        iters = 0
        start = time.perf_counter_ns()
        while time.perf_counter_ns() - start < 150_000_000:
            for _ in range(16):
                fn()
            iters += 16
        elapsed = time.perf_counter_ns() - start
        samples.append(elapsed / iters)
    samples.sort()
    median = (samples[4] + samples[5]) / 2.0
    p95 = samples[9]
    print(f"{name:<36} median={median:9.1f} ns/iter  p95={p95:9.1f} ns/iter  checksum={expected}")


if __name__ == "__main__":
    expected_cents, quot_fnv = verify_parity()
    assert expected_cents == 8637383, f"mul_div cents mismatch: {expected_cents}"
    assert quot_fnv == 0x272EA58F2BDCFFA8, f"quot_fnv64 mismatch: 0x{quot_fnv:016x}"
    print(f"parity_verified                      quot_fnv64=0x{quot_fnv:016x}  mul_div_cents={expected_cents}")
    bench("python_parse_format_100", 1890, run_parse_format_100)
    bench("python_mul_div_100", 8637383, run_mul_div_100)
