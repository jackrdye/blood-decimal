# Security Policy

## Scope

`blood-decimal` is a pure, deterministic, zero-capability (`caps: []`) fixed-point decimal library with zero network, filesystem, or floating-point dependencies. Its primary security surface is strict input parsing (`parse`) against untrusted strings (including adversarial scientific-notation exponents, excessive digit runs, malformed syntax, and integer boundary values) and overflow-safe arithmetic.

## Reporting a Vulnerability

If you discover a security or correctness issue (such as silent integer overflow, double-rounding, unbounded loop / DoS on untrusted decimal strings, or panic/trap on valid or invalid input), please report it privately via **GitHub Security Advisories** ("Security" → "Report a vulnerability") rather than opening a public issue.
