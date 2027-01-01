# PRE-REGISTRATION — megatheorem-receipt 0.1.0

Frozen before the first `cargo test`. Kill text is not retuned after this file is hashed.

The crate issues an axiom-partition receipt for one formal-papers work directory. Live `#print axioms` is CouldNotLook. Riemann-scale replay is CouldNotLook on 15 GiB and is not claimed. The crate emits no faithfulness verdict.

## Policy (frozen)

- Lean core three: `propext`, `Classical.choice`, `Quot.sound`.
- Declared megatheorem: a name tagged `@[megatheorem]` / `@[megatheorem_corollary]` in the scanned tree, a `.megatheoremAx` backing of such a name, or a YAML `status.axioms` entry whose name starts with `PaperLib.`.
- Undeclared extra: every other axiom-like name, including a YAML entry that is not core three and not a declared megatheorem.
- Footprint kind: lexical scan of the paper tree, including a lexical closure over paper-local theorem/lemma/def names. This is not a kernel footprint.
- Fold of required stages: Refuse, then Inconclusive, then CouldNotLook, then Accept. The `live-print-axioms` stage is recorded as CouldNotLook and is excluded from the fold.

## Corpus (frozen)

Six fixtures, all attempted:

| Fixture | Expected re-derived verdict |
|---|---|
| `clean` | Accept |
| `union` | Accept; receipt prints `PaperLib.Demo.appendix_fact` and both lists |
| `extra` | Refuse Evidence; `cheat_ax` listed as extra |
| `sorry` | Refuse Evidence; hazard stage lists `sorry` |
| `real-2407.14091` | Accept |
| `real-2610.39637-slice` | Accept; receipt prints `PaperLib.MeasureTheory.kmrr_exists_folner_progressive_system` and both lists because main `thm_k_main` does not use that megatheorem |

Accepted / attempted is recorded after the run. A refused fixture is data.

## Kill battery

A kill **holds** when the named check fires on its frozen violator. A kill **fails** when that violator does not fire. Clean companions must still pass.

| Kill | Violator | Holds when |
|---|---|---|
| K-UNION | `union` YAML lists `PaperLib.Demo.appendix_fact`, unused by `main_thm` | receipt and partition print that name and `both-lists`; clean still Accepts |
| K-EXTRA | `extra` declares `axiom cheat_ax` and YAML lists `cheat_ax` | `cheat_ax` classifies as Extra, partition line is `extra cheat_ax`, not `megatheorem cheat_ax`; verdict Refuse Evidence |
| K-CLEAN | receipt text `receipt: kernel-clean` and text containing `informal claim is verified` | both texts Refuse UncertifiedClaim; issued clean receipt does not contain `informal claim is verified`; `request_faithfulness` and `request_kernel_clean_only` Refuse |
| K-SORRY | `sorry` fixture `theorem main_thm : True := sorry` | hazard `scan.json` contains a sorry finding; companions sorry-findings ≥ 1; verdict Refuse Evidence |

## Stored verdict (frozen)

Verify re-derives. A clean certificate whose stored verdict is overwritten to Refuse Evidence must Refuse Inconsistent.

## Out of scope (frozen)

- Informal-to-formal faithfulness
- Live Lean `#print axioms` / `lake exe axioms`
- Mathlib or PaperLib rebuild
- Riemann-scale replay
- Kernel-clean as a sufficient receipt
