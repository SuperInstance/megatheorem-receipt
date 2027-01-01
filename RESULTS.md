# RESULTS — megatheorem-receipt 0.1.0

Measured on 2026-12-31 from `/home/proart/tmp/grok7-build/megatheorem-receipt`.
Every rate is printed with its denominator.

The crate issues an axiom-partition receipt. Live `#print axioms` was not run.
Riemann-scale replay was not run.

## Gates

| Gate | Result |
|---|---|
| `cargo test` (stable rustc 1.99.1) | 12/12 passed (1 unit, 9 integration, 2 doctest) |
| `cargo +1.70.0 test` | 12/12 passed (1 unit, 9 integration, 2 doctest) |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `PRE-REGISTRATION.md` sha256 re-check | `9fe3c05a98271d8cc31f43b27fd4c097c7b2f5ced5d99b3751cfec900e549f77` matches `PRE-REGISTRATION.sha256` |

## Fixture corpus

`cargo run --example summary` attempted 6/6 fixtures.

| Fixture | Re-derived verdict | Companions |
|---|---|---|
| `clean` | ACCEPT | extra-clean 1/1; sorry 0/1; yaml-unused 0/0 |
| `union` | ACCEPT | extra-clean 2/2; sorry 0/1; yaml-unused 1/1 |
| `extra` | REFUSE-EVIDENCE | extra-clean 0/1; sorry 0/1; yaml-unused 0/0 |
| `sorry` | REFUSE-EVIDENCE | extra-clean 0/1; sorry 1/1; yaml-unused 0/0 |
| `real-2407.14091` | ACCEPT | extra-clean 1/1; sorry 0/4; yaml-unused 0/0 |
| `real-2610.39637-slice` | ACCEPT | extra-clean 3/3; sorry 0/3; yaml-unused 1/1 |

| Rate | Value |
|---|---|
| Accept / attempted | 4/6 |
| Refuse / attempted | 2/6 |
| Kill holds / kills | 4/4 |

The two Refuse fixtures are the seeded `extra` and `sorry` violators. They were recorded, not dropped.

## Kill battery

A kill holds when the named check fires on its frozen violator. Clean companions still passed.

| Kill | Result |
|---|---|
| K-UNION | holds (1/1): YAML megatheorem `PaperLib.Demo.appendix_fact` printed; both lists printed; clean Accept |
| K-EXTRA | holds (1/1): `cheat_ax` classified Extra; partition line `extra cheat_ax`; Refuse Evidence |
| K-CLEAN | holds (1/1): kernel-clean-only text and `informal claim is verified` text Refuse UncertifiedClaim |
| K-SORRY | holds (1/1): hazard stage lists `sorry`; sorry-findings 1/1; Refuse Evidence |

Stored-verdict overwrite on the clean certificate Refused Inconsistent (1/1).

## Honest limits

- Footprint kind is a lexical scan, not kernel `#print axioms`. Live print is CouldNotLook (0/1 papers rebuilt).
- `real-2610.39637-slice` is 3 Lean files plus YAML from a larger paper tree, not the full work directory.
- Riemann-scale replay is CouldNotLook on 15 GiB (0/1 replays). No local replay is claimed.
- The crate emits no faithfulness verdict.
