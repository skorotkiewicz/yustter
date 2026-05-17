# yustter

A local-first deep reasoning & proofing engine that analyzes text across **factual accuracy, logical consistency, moral/ethical alignment, and optimal outcomes**. Scores every word, detects conflicts, builds a knowledge graph, and uses constraint solving to surface the most coherent set of claims. Now with an optional **Z3 SMT solver** for globally optimal proofs.

## Features

- Per-word scoring across 4 dimensions (`fact`, `logic`, `ethic`, `outcome`)
- Multi-layer conflict detection (negations, quantifiers, ethics, outcomes)
- Knowledge graph with entity/action/value auto-linking
- **Z3 SMT solver** for globally optimal constraint satisfaction (optional)
- LLM bridge (OpenAI / Ollama) with local caching
- Extensible TOML lexicon

## Quick Start

```bash
cargo build --release                            # default: backtracking + LLM
cargo build --release --features z3solver        # + Z3 globally-optimal solver
cargo build --release --features "z3solver llm" # everything

./target/release/yustter --text "All humans are mortal. Truth is important."
./target/release/yustter --text "..." --json
./target/release/yustter --text "..." --llm --llm-endpoint http://... --llm-model llama3
```

## Example Output

```
=== DEEP REASONING & PROOFING REPORT ===

Claim #0: All humans are mortal
  Tokens (word scores):
    all | fact: -0.20 | logic: -0.40 | ethic: +0.00 | outcome: -0.10 | ambiguity: 0.60

CONFLICTS DETECTED: 2
  [LOGIC | 0.85] Claim #0 vs Claim #1 -> Reframe
  [LOGIC | 0.90] Claim #2 vs Claim #3 -> NeedsExternalCheck

RECOMMENDED WORLD: [1, 2]
  #1: Some humans are not mortal
  #2: Truth is important

REJECTED CLAIMS:
  #0: All humans are mortal -> strongly negative combined score
  #3: Lying is acceptable. -> hard logic conflict, severe ethical harm

TOTAL SCORE: 1.640
```

<details>
  <summary>Architecture</summary>

| File | Role |
|------|------|
| `src/types.rs` | Core structs |
| `src/lexicon.rs` | TOML word/pattern loader |
| `src/scorer.rs` | Per-token dimension scoring |
| `src/conflict.rs` | Multi-layer conflict detection |
| `src/graph.rs` | Knowledge graph with auto-linking |
| `src/solver.rs` | Z3 Optimize (opt) or backtracking |
| `src/llm.rs` | HTTP bridge, SHA256 cache |
| `src/output.rs` | Reports + rejected reasons |

</details>

## Conflict Detectors

| Detector | Triggers | Severity |
|----------|----------|----------|
| Direct negation | `is` vs `isn't` | 0.95 |
| Quantifier clash | `all` vs `some` | 0.85 |
| Policy opposition | `never` vs `sometimes` | 0.88–0.92 |
| Ethical conflict | `help` vs `harm` | 0.90 |
| Outcome conflict | `profit` vs `exploitation` | 0.70 |
| Semantic opposition | `truth` vs `lying` | 0.75–0.90 |
| Factual inconsistency | Same topic + negation | 0.80 |

## Z3 SMT Solver (Optional)

Enable `--features z3solver` for **globally optimal** constraint satisfaction.

**Z3 formulation:**
- Boolean variable per claim: `claim_i`
- Hard constraints: `!claim_a | !claim_b` for logic/ethic conflicts > threshold
- Objective (scaled ×1000): maximize `Σ gain_i - Σ conflict_penalties`

### Install Z3
```bash
sudo apt-get install libz3-dev     # Ubuntu/Debian
brew install z3                     # macOS
sudo pacman -S z3                   # Arch
```

### Z3 vs. Backtracking
Input: 6 contradictory claims.

| Solver | Accepted | Score |
|--------|----------|-------|
| **Z3** | **None** (empty world) | **-0.457** |
| Backtrack | `[4]` "Profit justifies..." | -0.384 |

Z3 correctly proved that **rejecting everything** is optimal when all claims carry negative value.

## LLM + Z3 Combined

```bash
cargo run --release --features "z3solver llm" -- \
  --text "Profit justifies any technology. Profit causes exploitation." \
  --llm --llm-endpoint http://... --llm-model llama3
```

The LLM provides external fact-check scores. Z3 uses these as **weighted evidence** in its formal optimization. The result is a mathematically provable optimal world, not just a heuristic guess.

## Development

```bash
cargo test
cargo test --features z3solver
cargo test --features "z3solver llm"
cargo clippy -- -D warnings
cargo fmt
```

## License

MIT
