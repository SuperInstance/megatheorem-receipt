# megatheorem-receipt

An axiom-partition receipt for one formal-papers work directory.

A released paper can be kernel-clean and still assume literature theorems.
PaperLib states those as megatheorems. This crate reads one work directory,
splits each named theorem's lexical footprint into the Lean core three, a
declared PaperLib megatheorem, and an undeclared extra, and records
`formalization.yaml` `status.axioms` beside that scan. When the YAML union
lists a megatheorem the named main theorem does not use, the receipt prints
both lists.

The crate does not judge informal-to-formal faithfulness. It refuses a
receipt that reports only "kernel-clean". Live `#print axioms` is
CouldNotLook: the crate does not invoke Lean. Riemann-scale replay is
CouldNotLook on this machine's 15 GiB and is not claimed.

`verify` re-derives the chain from the retained bodies. The stored verdict
is never trusted.

## What a stranger can verify

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Those commands re-derive:

- that the clean fixture issues and verifies;
- that a YAML megatheorem unused by the main theorem is printed on both lists;
- that an undeclared axiom is classified as extra, not as a megatheorem;
- that a `sorry` in the paper tree appears in the hazard stage;
- that a stored verdict is not trusted.

```rust
use megatheorem_receipt::{issue, verify};

let certificate = issue().expect("the clean fixture issues");
let report = verify(&certificate);
assert!(report.accepted());
assert!(certificate.receipt_text.contains("partition-core"));
assert!(certificate.receipt_text.contains("yaml-axioms"));
assert!(!certificate
    .receipt_text
    .to_lowercase()
    .contains("informal claim is verified"));
```

## Fixtures

| Fixture | Role |
|---|---|
| `clean` | constructed core-three paper |
| `union` | YAML lists a megatheorem the main theorem does not use |
| `extra` | undeclared `cheat_ax` |
| `sorry` | `sorry` in the paper tree |
| `real-2407.14091` | fetched formal-papers-2024 work directory |
| `real-2610.39637-slice` | fetched YAML plus three Lean files from a megatheorem paper |

The lexical scan is not a kernel footprint. Transitive axiom use that never
appears as a name in the paper tree is outside this scan. Live `#print axioms`
stays CouldNotLook without the paper's pinned Lean.

## Limits

- No faithfulness verdict.
- No local Lean rebuild of a formal-papers package.
- No Riemann-scale replay.
- `publish = false` at the 0.1.0 session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
