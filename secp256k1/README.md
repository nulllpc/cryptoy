# Problem Description

**Build a pure-Rust, zero-dependency secp256k1 library** that applies the design philosophy of `@noble/curves` to the Rust ecosystem, filling the gap between `k256` (widely used but unaudited, 10+ crate dependency graph) and the C-backed `secp256k1` crate (audited via its C library, but requires a C toolchain).

**Core constraints:**
- Pure Rust, zero transitive dependencies
- `no_std`-first (primary targets: RISC-V, Cortex-M, WASM)
- Small enough surface area that one auditor can read all of it in a day
- Constant-time guarantees that are *verified*, not just claimed
- Single author owns the security claims

**Why this gap exists:**
- Rust's easy C-FFI removes the JS-level pain that motivated noble
- RustCrypto is a collective with no single commercial funder
- `k256`'s dependency graph makes audits expensive
- No one has combined: small surface + CT verification in CI + focused scope

**Key differentiators from existing options:**

| | `k256` | `libsecp256k1` (C) | This project |
|---|---|---|---|
| Pure Rust | ✓ | ✗ | ✓ |
| Zero deps | ✗ (~10 crates) | N/A | ✓ |
| `no_std` | supported | painful | first-class |
| CT verified in CI | ✗ | ctgrind (C) | ✓ (ctgrind + dudect) |
| Auditable in 1 day | ✗ | N/A | ✓ |
| Public/Secret type system | ✗ | ✗ | ✓ |

---

# Acceptance Criteria

## Functional

- [ ] ECDSA sign + verify (secp256k1)
- [ ] Schnorr sign + verify (BIP-340)
- [ ] ECDH
- [ ] Point compression / decompression
- [ ] Scalar multiplication (variable-base and fixed-base)
- [ ] Key derivation (private → public)

## Correctness

- [ ] All NIST CAVP/ACVP ECDSA test vectors pass
- [ ] All BIP-340 Schnorr test vectors pass
- [ ] All Wycheproof secp256k1 test vectors pass
- [ ] 10M+ differential tests against `k256` with zero mismatches
- [ ] `cargo-fuzz` runs for 24h with no crashes or divergences

## Constant-Time Verification

- [ ] `ctgrind` (Valgrind) clean on all secret-dependent functions, x86-64
- [ ] `ctgrind` clean on all secret-dependent functions, ARM64 (QEMU or hardware)
- [ ] `dudect` |t| < 4.5 on all CT paths (release mode, `opt-level` 2 and 3)
- [ ] CI gate: release is blocked if any CT check fails

## Build / Target

- [ ] Compiles with `--no-default-features` on `thumbv7em-none-eabihf` (Cortex-M4)
- [ ] Compiles with `--no-default-features` on `riscv32imc-unknown-none-elf`
- [ ] Compiles to WASM (`wasm32-unknown-unknown`)
- [ ] Zero `unsafe` blocks (or: every `unsafe` block has a `// SAFETY:` comment and is ≤ 5 lines)
- [ ] Zero transitive dependencies in `Cargo.lock`

## Performance (stretch, not blocking)

- [ ] Within 2× of `k256` on scalar multiplication (x86-64, release)
- [ ] Within 3× of `libsecp256k1` on verification (x86-64, release)

## Documentation / Review

- [ ] Public/Secret type-marking: secret-dependent ops are type-level distinct from public ones
- [ ] README states CT guarantees explicitly, links to CI evidence
- [ ] At least one external code review (RustCrypto GitHub, Zulip, or crypto.stackexchange)
- [ ] Published assembly for hot paths (scalar mul, field mul) included in repo or docs

---

## Non-Goals (explicitly out of scope)

- Multi-curve support (this is secp256k1 only)
- Trait-based generic curve abstraction
- Batch verification (nice-to-have, not a blocker)
- Formal verification (Lean/Verus) — stretch goal for v2
- SIMD field arithmetic — stretch goal, not required for v1

---

## "I've Made It" Definition

The project is "done" (v1.0) when:
1. All functional + correctness + CT criteria above are met
2. The entire source is under ~3,000 lines (excluding tests)
3. A stranger can read the code in an afternoon and state, "I believe this is correct and constant-time"
4. CI publishes a green ctgrind + dudect report on every commit
