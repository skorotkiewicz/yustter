# yustter

A local-first deep reasoning & proofing engine that analyzes text and decisions across **factual accuracy, logical consistency, moral/ethical alignment, and optimal outcomes**. It scores every word, detects conflicts, builds a knowledge graph, and uses constraint solving to surface the most coherent set of claims.

---

## Features

- **Per-word dimension scoring** — every token gets a score vector `[fact, logic, ethic, outcome]` and an ambiguity metric
- **Multi-layer conflict detection** — negations, quantifier clashes, ethical contradictions, outcome conflicts, semantic oppositions
- **Knowledge graph** — auto-links entities, actions, and values; detects cyclic dependencies
- **Constraint solver** — greedy backtracking with hard ethical constraints to find the most consistent "world"
- **Optional LLM bridge** — fact-checking and ethics analysis via OpenAI/Ollama with local caching
- **Extensible lexicon** — edit `data/default_lexicon.toml` to add new words, scores, and regex patterns

---

## Quick Start

```bash
# Build
cargo build --release

# Analyze a paragraph
./target/release/yustter \
  --text "All humans are mortal. Some humans are not mortal. Truth is important. Lying is acceptable."

# JSON output
./target/release/yustter --text "..." --json

# Custom lexicon
./target/release/yustter --text "..." --lexicon my_lexicon.toml

# With LLM enrichment (requires API key)
./target/release/yustter \
  --text "..." \
  --llm \
  --llm-endpoint https://api.openai.com/v1/chat/completions \
  --llm-key $OPENAI_API_KEY
```

---

## Example Output

```
=== DEEP REASONING & PROOFING REPORT ===

CLAIMS ANALYZED: 4

Claim #0: All humans are mortal
  Tokens (word scores):
    all          | fact: -0.20 | logic: -0.40 | ethic: +0.00 | outcome: -0.10 | ambiguity: 0.60
    humans       | fact: +0.00 | logic: +0.00 | ethic: +0.00 | outcome: +0.00 | ambiguity: 1.00
    ...

CONFLICTS DETECTED: 2
  [LOGIC | severity 0.85] Claim #0 vs Claim #1 -> Reframe
  [LOGIC | severity 0.90] Claim #2 vs Claim #3 -> NeedsExternalCheck

RECOMMENDED WORLD (accepted claims): [1, 2]
  #1: Some humans are not mortal
  #2: Truth is important

TOTAL SCORE: 1.640
```

---

## Architecture

| Module | Responsibility |
|--------|----------------|
| `src/types.rs` | Core data structures (`TokenScore`, `Claim`, `Conflict`, `Analysis`) |
| `src/lexicon.rs` | TOML lexicon loader with word entries and regex patterns |
| `src/input.rs` | Sentence segmentation and Unicode word tokenization |
| `src/scorer.rs` | Per-token dimension scoring against the lexicon |
| `src/conflict.rs` | Multi-layer conflict detection heuristics |
| `src/graph.rs` | `petgraph`-based knowledge graph with auto-linking |
| `src/solver.rs` | Weighted constraint satisfaction with ethical hard constraints |
| `src/llm.rs` | Optional HTTP bridge + SHA256-based JSON cache |
| `src/output.rs` | Human-readable reports and JSON formatter |

---

## Lexicon

The default lexicon lives at `data/default_lexicon.toml`. Each word gets optional scores:

```toml
[[words]]
key = "always"
fact = -0.3
logic = -0.5
ethic = 0.0
outcome = -0.2
tags = ["absolute", "universal_quantifier"]
```

Patterns apply regex-based bonuses to all tokens in a matching sentence:

```toml
[[patterns]]
regex = "\\b(?:is not|isn't)\\b"
logic = -0.4
tags = ["negation_pattern"]
```

Scores are in the range `[-1, 1]` where negative values flag risk (absolutes, deception, harm) and positive values signal strength (hedges, honesty, benefit).

---

## Dimensions of Correctness

1. **Factual accuracy** — claims match verifiable knowledge (LLM-assisted when enabled)
2. **Logical consistency** — no contradictions; deductive closure holds
3. **Moral/Ethical alignment** — respects minimal harm and fairness principles
4. **Optimal outcome** — Pareto-efficient or utility-maximizing paths given constraints

---

## Invariants

- No two accepted claims may share a `Logic` conflict with severity > 0.8
- Every `Ethic` conflict with severity > 0.9 must produce a `ResolutionHint`
- The solver terminates in `< O(2^n)` by pruning early on hard conflicts

---

## LLM Contract

When `--llm` is enabled, the engine sends structured requests:

```json
{
  "claim": "...",
  "context": "...",
  "ask": "fact_check"
}
```

Expected response:

```json
{
  "score": 0.8,
  "confidence": 0.95,
  "explanation": "..."
}
```

Responses are cached locally by SHA256 hash in `.yustter_cache/`.

---

## Development

```bash
cargo check
cargo test
cargo clippy -- -D warnings
cargo fmt
```

---

## License

MIT
