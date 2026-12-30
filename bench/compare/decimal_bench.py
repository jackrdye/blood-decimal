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


def run_parse_format_100() -> int:
    iter_sum = 0
    for rep in range(10):
        for raw in INPUTS:
            d = Decimal(raw)
            t = d.as_tuple()
            mag = 0
            for dig in t.digits:
                mag = mag * 10 + dig
            s = f"{d:f}"
            iter_sum += len(s) + (mag & 0xFF) + rep
    return iter_sum


def run_mul_div_100() -> int:
    rate = Decimal("1.085246")
    divisor = Decimal("3.0")
    price = Decimal("1234.56")
    step_inc = Decimal("13.79")
    q2 = Decimal("0.01")
    iter_sum = 0
    for _ in range(100):
        scaled = price * rate
        quot = scaled / divisor
        rounded = quot.quantize(q2, rounding=ROUND_HALF_EVEN)
        cents = int((abs(rounded) * 100).to_integral_value())
        iter_sum += cents
        price += step_inc
    return iter_sum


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
    bench("python_parse_format_100", 10640, run_parse_format_100)
    bench("python_mul_div_100", 6935319, run_mul_div_100)
