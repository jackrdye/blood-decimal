use std::hint::black_box;
use std::time::Instant;

const MAX_U96: u128 = (1u128 << 96) - 1;
const MAX_SCALE: u8 = 28;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Decimal {
    mag: u128, // 0..=(2^96 - 1)
    scale: u8, // 0..=28
    negative: bool,
}

impl Decimal {
    const ZERO: Decimal = Decimal { mag: 0, scale: 0, negative: false };

    fn pow10(exp: u8) -> u128 {
        let mut p: u128 = 1;
        for _ in 0..exp {
            p *= 10;
        }
        p
    }

    fn parse(s: &str) -> Result<Decimal, &'static str> {
        let b = s.as_bytes();
        let n = b.len();
        if n == 0 {
            return Err("empty");
        }
        let mut pos = 0usize;
        let mut negative = false;
        if b[0] == b'-' {
            negative = true;
            pos = 1;
        } else if b[0] == b'+' {
            pos = 1;
        }
        let mut dot_pos = n;
        let mut exp_pos = n;
        let mut total_digits = 0usize;
        let mut frac_digits = 0usize;
        let mut first_nz = n;
        let mut last_nz = n;
        while pos < n {
            let ch = b[pos];
            if ch.is_ascii_digit() {
                total_digits += 1;
                if dot_pos != n {
                    frac_digits += 1;
                }
                if ch != b'0' {
                    if first_nz == n {
                        first_nz = pos;
                    }
                    last_nz = pos;
                }
                pos += 1;
            } else if ch == b'.' {
                if dot_pos != n {
                    return Err("dot");
                }
                dot_pos = pos;
                pos += 1;
            } else if ch == b'e' || ch == b'E' {
                exp_pos = pos;
                pos += 1;
                break;
            } else {
                return Err("char");
            }
        }
        if total_digits == 0 {
            return Err("nodigits");
        }
        let mut exp_val: i64 = 0;
        if exp_pos != n {
            if pos >= n {
                return Err("exp");
            }
            let mut exp_neg = false;
            if b[pos] == b'-' {
                exp_neg = true;
                pos += 1;
            } else if b[pos] == b'+' {
                pos += 1;
            }
            if pos >= n {
                return Err("exp");
            }
            let mut exp_mag: i64 = 0;
            while pos < n {
                let ch = b[pos];
                if !ch.is_ascii_digit() {
                    return Err("exp");
                }
                if exp_mag < 1_000_000_000_000_000 {
                    exp_mag = exp_mag * 10 + (ch - b'0') as i64;
                }
                pos += 1;
            }
            exp_val = if exp_neg { -exp_mag } else { exp_mag };
        }
        let raw_scale = (frac_digits as i64) - exp_val;
        if first_nz == n {
            let z_scale = raw_scale.clamp(0, MAX_SCALE as i64) as u8;
            return Ok(Decimal { mag: 0, scale: z_scale, negative: false });
        }
        let mant_end = if exp_pos != n { exp_pos } else { n };
        let min_scale_mant: i64 = if dot_pos == n {
            -((mant_end - 1 - last_nz) as i64)
        } else if last_nz < dot_pos {
            -((dot_pos - 1 - last_nz) as i64)
        } else {
            (last_nz - dot_pos) as i64
        };
        let min_scale = min_scale_mant - exp_val;
        if min_scale > MAX_SCALE as i64 || min_scale < -28 {
            return Err("overflow");
        }
        let mut mag: u128 = 0;
        for &ch in &b[first_nz..=last_nz] {
            if ch != b'.' {
                mag = mag * 10 + (ch - b'0') as u128;
                if mag > MAX_U96 {
                    return Err("overflow");
                }
            }
        }
        let mut cur_scale: u8 = if min_scale < 0 {
            let factor = Self::pow10((-min_scale) as u8);
            match mag.checked_mul(factor) {
                Some(scaled) if scaled <= MAX_U96 => {
                    mag = scaled;
                    0
                }
                _ => return Err("overflow"),
            }
        } else {
            min_scale as u8
        };
        let target_scale = raw_scale.clamp(0, MAX_SCALE as i64) as u8;
        while cur_scale < target_scale {
            match mag.checked_mul(10) {
                Some(scaled) if scaled <= MAX_U96 => {
                    mag = scaled;
                    cur_scale += 1;
                }
                _ => break,
            }
        }
        Ok(Decimal { mag, scale: cur_scale, negative })
    }

    fn format_str(self) -> String {
        let s = self.scale as usize;
        if self.mag == 0 {
            if s == 0 {
                return "0".to_string();
            }
            let mut out = String::with_capacity(s + 2);
            out.push_str("0.");
            for _ in 0..s {
                out.push('0');
            }
            return out;
        }
        let mut rev = [0u8; 32];
        let mut dlen = 0usize;
        let mut cur = self.mag;
        while cur > 0 {
            let q = cur / 1_000_000_000;
            let mut rem = (cur % 1_000_000_000) as u64;
            if q > 0 {
                for _ in 0..9 {
                    rev[dlen] = b'0' + (rem % 10) as u8;
                    dlen += 1;
                    rem /= 10;
                }
            } else {
                while rem > 0 {
                    rev[dlen] = b'0' + (rem % 10) as u8;
                    dlen += 1;
                    rem /= 10;
                }
            }
            cur = q;
        }
        let mut out = Vec::with_capacity(dlen + s + 4);
        if self.negative {
            out.push(b'-');
        }
        if s == 0 {
            for i in (0..dlen).rev() {
                out.push(rev[i]);
            }
        } else if dlen <= s {
            out.push(b'0');
            out.push(b'.');
            for _ in 0..(s - dlen) {
                out.push(b'0');
            }
            for i in (0..dlen).rev() {
                out.push(rev[i]);
            }
        } else {
            let int_digits = dlen - s;
            for emitted in 0..dlen {
                if emitted == int_digits {
                    out.push(b'.');
                }
                out.push(rev[dlen - 1 - emitted]);
            }
        }
        // Safety: all bytes are ASCII digits, '-', or '.'.
        unsafe { String::from_utf8_unchecked(out) }
    }

    fn checked_add(self, rhs: Decimal) -> Decimal {
        let target_scale = self.scale.max(rhs.scale);
        let a = self.mag * Self::pow10(target_scale - self.scale);
        let b = rhs.mag * Self::pow10(target_scale - rhs.scale);
        if self.negative == rhs.negative {
            let sum = a + b;
            Decimal { mag: sum, scale: target_scale, negative: if sum == 0 { false } else { self.negative } }
        } else if a >= b {
            let diff = a - b;
            Decimal { mag: diff, scale: target_scale, negative: if diff == 0 { false } else { self.negative } }
        } else {
            Decimal { mag: b - a, scale: target_scale, negative: rhs.negative }
        }
    }

    fn checked_mul(self, rhs: Decimal) -> Decimal {
        let mag = self.mag * rhs.mag;
        let scale = self.scale + rhs.scale;
        let neg = if mag == 0 { false } else { self.negative != rhs.negative };
        Decimal { mag, scale, negative: neg }
    }

    fn checked_div_half_even(self, rhs: Decimal) -> Decimal {
        let neg = self.negative != rhs.negative;
        let mut scale = self.scale.saturating_sub(rhs.scale);
        let num = if rhs.scale > self.scale {
            self.mag * Self::pow10(rhs.scale - self.scale)
        } else {
            self.mag
        };
        let mut q = num / rhs.mag;
        let mut rem = num % rhs.mag;
        while rem != 0 && scale < MAX_SCALE {
            let Some(q10) = q.checked_mul(10) else { break };
            if q10 > MAX_U96 {
                break;
            }
            let r10 = rem * 10;
            let digit = r10 / rhs.mag;
            let next_q = q10 + digit;
            if next_q > MAX_U96 {
                break;
            }
            q = next_q;
            rem = r10 % rhs.mag;
            scale += 1;
        }
        if rem != 0 {
            let diff = rhs.mag - rem;
            if rem > diff || (rem == diff && (q & 1) == 1) {
                q += 1;
            }
        }
        Decimal { mag: q, scale, negative: if q == 0 { false } else { neg } }
    }

    fn round_dp_half_even(self, dp: u8) -> Decimal {
        if self.scale <= dp || self.mag == 0 {
            return self;
        }
        let drop = self.scale - dp;
        let mut q = self.mag;
        let mut last_digit = 0u128;
        let mut lower_nonzero = false;
        for i in 0..drop {
            if i > 0 && last_digit != 0 {
                lower_nonzero = true;
            }
            last_digit = q % 10;
            q /= 10;
        }
        let round_up = last_digit > 5
            || (last_digit == 5 && (lower_nonzero || (q & 1) == 1));
        if round_up {
            q += 1;
        }
        Decimal { mag: q, scale: dp, negative: if q == 0 { false } else { self.negative } }
    }
}

const INPUTS: [&str; 10] = [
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
];

const EXPECTED_FORMATS: [&str; 10] = [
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
];

fn verify_parity() -> (u64, u64) {
    for (raw, expected) in INPUTS.iter().zip(EXPECTED_FORMATS.iter()) {
        let got = Decimal::parse(raw).unwrap().format_str();
        assert_eq!(&got, expected, "format mismatch for {}", raw);
    }
    let rate = Decimal::parse("1.085246").unwrap();
    let divisor = Decimal::parse("3.0").unwrap();
    let mut price = Decimal::parse("2250.56").unwrap();
    let step_inc = Decimal::parse("2.77").unwrap();
    let mut total = Decimal::parse("0.00").unwrap();
    let mut fnv: u64 = 0xCBF29CE484222325;
    for _ in 0..100 {
        let scaled = price.checked_mul(rate);
        let quot = scaled.checked_div_half_even(divisor);
        let q_str = quot.format_str();
        for &b in q_str.as_bytes() {
            fnv ^= b as u64;
            fnv = fnv.wrapping_mul(0x100000001B3);
        }
        let rounded = quot.round_dp_half_even(2);
        total = total.checked_add(rounded);
        price = price.checked_add(step_inc);
    }
    (total.mag as u64, fnv)
}

fn run_parse_format_100() -> u64 {
    let mut iter_sum: u64 = 0;
    for rep in 0u64..10 {
        for &raw in &INPUTS {
            let d = Decimal::parse(raw).unwrap_or(Decimal::ZERO);
            let s = d.format_str();
            iter_sum = iter_sum
                .wrapping_add(s.len() as u64)
                .wrapping_add(rep);
        }
    }
    iter_sum
}

fn run_mul_div_100() -> u64 {
    let rate = Decimal::parse("1.085246").unwrap();
    let divisor = Decimal::parse("3.0").unwrap();
    let base_price = Decimal::parse("2250.56").unwrap();
    let step_inc = Decimal::parse("2.77").unwrap();
    let zero_cents = Decimal::parse("0.00").unwrap();
    let mut price = base_price;
    let mut total = zero_cents;
    for _ in 0..100 {
        let scaled = price.checked_mul(rate);
        let quot = scaled.checked_div_half_even(divisor);
        let rounded = quot.round_dp_half_even(2);
        total = total.checked_add(rounded);
        price = price.checked_add(step_inc);
    }
    total.mag as u64
}

fn bench<F: FnMut() -> u64>(name: &str, expected: u64, mut f: F) {
    let first = f();
    assert_eq!(first, expected, "checksum mismatch for {}", name);
    // Warmup
    let mut acc = 0u64;
    for _ in 0..1000 {
        acc = acc.wrapping_add(black_box(f()));
    }
    let mut samples = Vec::with_capacity(10);
    for _ in 0..10 {
        let mut iters = 0u64;
        let start = Instant::now();
        while start.elapsed().as_millis() < 150 {
            for _ in 0..128 {
                acc = acc.wrapping_add(black_box(f()));
            }
            iters += 128;
        }
        let elapsed_ns = start.elapsed().as_nanos() as f64;
        samples.push(elapsed_ns / iters as f64);
    }
    black_box(acc);
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = (samples[4] + samples[5]) / 2.0;
    let p95 = samples[9];
    println!("{:<36} median={:9.1} ns/iter  p95={:9.1} ns/iter  checksum={}", name, median, p95, expected);
}

fn main() {
    let (expected_cents, quot_fnv) = verify_parity();
    assert_eq!(expected_cents, 8637383, "mul_div cents mismatch");
    assert_eq!(quot_fnv, 0x272EA58F2BDCFFA8, "quot_fnv64 mismatch");
    println!("parity_verified                      quot_fnv64=0x{:016x}  mul_div_cents={}", quot_fnv, expected_cents);
    bench("rust_parse_format_100", 1890, run_parse_format_100);
    bench("rust_mul_div_100", 8637383, run_mul_div_100);
}
