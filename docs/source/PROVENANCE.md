# Provenance

Fetched 2026-12-31. Copies live under `docs/source/formal-papers/`.

| File | URL | sha256 |
|---|---|---|
| `README.md` | https://raw.githubusercontent.com/google-deepmind/formal-papers/main/README.md | `74071ca83b4bba0f7f7031564a5723a86198113f28022e7d07a123553090d027` |
| `formal-papers-2026-README.md` | https://raw.githubusercontent.com/google-deepmind/formal-papers-2026/main/README.md | `a147c972a82071d284a3ee0714123b7665c582572123e346a4c47399ec4c92ad` |
| `Axioms.lean` | https://raw.githubusercontent.com/google-deepmind/formal-papers/main/scripts/Axioms.lean | `52eb6dcb435bc0d5f00a520b6121df561b6a45ffeadfbee0e479858663fcb1f0` |
| `2407.14091-formalization.yaml` | https://raw.githubusercontent.com/google-deepmind/formal-papers-2024/main/arxiv/2407.14091/formalization.yaml | `2adb11bf2932fe74585b032906356578547455600a570dd6abcee318c9930a78` |
| `2610.39637-formalization.yaml` | https://raw.githubusercontent.com/google-deepmind/formal-papers-2026/main/arxiv/2610.39637/formalization.yaml | `270c612010592ad7944b4bce0253092c2496f8d8060159ddf375dc2140777bdf` |
| `2610.39637-README.md` | https://raw.githubusercontent.com/google-deepmind/formal-papers-2026/main/arxiv/2610.39637/README.md | `0410713318084fe79924bbb0f7b88bd379d83a70d667925e81be1797de3b0480` |

Work-directory fixtures:

- `fixtures/real-2407.14091/` — sparse copy of `google-deepmind/formal-papers-2024` `arxiv/2407.14091` (Lean files, YAML, toolchain, lakefile, lake-manifest, README). `job.mtr1` is a receipt overlay, not part of the upstream tree.
- `fixtures/real-2610.39637-slice/` — YAML, toolchain, lakefile, and three Lean files (`Defs.lean`, `ThmKMain.lean`, `DensityRamseySums.lean`) from `google-deepmind/formal-papers-2026` `arxiv/2610.39637`. The full paper tree is larger than this slice. `job.mtr1` is a receipt overlay.

Composed organs, crates.io checksums fetched 2026-12-31:

- receipt-ledger 0.1.0 `d42a524677e6b314a61ea4e7c363b38bb6533e1f78ebdb1f578be5812005f4c3`
- honest-core 0.1.2 `1fadb8ae8566dec99ffaa2a59133844d53e8469182cc49fe32cc7471af01001f`
- manifest-audit-verifier 0.1.1 `e584083d32e05d355f1a49804d19c0487469801e47fe1d407e81ecd499d088be`
- lean-trust-scan 0.1.6 `92aeb9fbee84018b2c093ce1918c3aa0b61e89069519f2bee15c1f4acc6a47dc`

The frontier spec is rank-3 `megatheorem-receipt` in the grok7 Lean-lane note. Scout policy `declared-extra` is named in `SCOUT-PROOF-RECEIPT.md`.
