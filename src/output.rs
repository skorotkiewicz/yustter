use crate::types::{Analysis, ConflictKind};

pub fn print_report(analysis: &Analysis) {
    println!("\n=== DEEP REASONING & PROOFING REPORT ===\n");

    println!("CLAIMS ANALYZED: {}", analysis.claims.len());
    println!();

    for claim in &analysis.claims {
        println!("Claim #{}: {}", claim.id, claim.text);
        if let Some(llm) = claim.llm_fact_score {
            println!("  LLM fact-check score: {:+.2}", llm);
        }
        println!("  Tokens (word scores):");
        for token in &claim.tokens {
            println!(
                "    {:12} | fact: {:+.2} | logic: {:+.2} | ethic: {:+.2} | outcome: {:+.2} | ambiguity: {:.2}",
                token.token, token.fact, token.logic, token.ethic, token.outcome, token.ambiguity
            );
        }
        println!();
    }

    if analysis.conflicts.is_empty() {
        println!("No conflicts detected.\n");
    } else {
        println!("CONFLICTS DETECTED: {}", analysis.conflicts.len());
        for conflict in &analysis.conflicts {
            let kind_str = match conflict.kind {
                ConflictKind::Logic => "LOGIC",
                ConflictKind::Ethic => "ETHIC",
                ConflictKind::Fact => "FACT",
                ConflictKind::Outcome => "OUTCOME",
            };
            println!(
                "  [{} | severity {:.2}] Claim #{} vs Claim #{} -> {:?}",
                kind_str,
                conflict.severity,
                conflict.claim_a,
                conflict.claim_b,
                conflict.resolution
            );
        }
        println!();
    }

    // Accepted claims
    if analysis.recommended_world.is_empty() {
        println!("RECOMMENDED WORLD: (empty - no consistent set found)");
    } else {
        println!(
            "RECOMMENDED WORLD (accepted claims): {:?}",
            analysis.recommended_world
        );
        let accepted_texts: Vec<_> = analysis
            .claims
            .iter()
            .filter(|c| analysis.recommended_world.contains(&c.id))
            .map(|c| format!("  #{}: {}", c.id, c.text))
            .collect();
        for t in accepted_texts {
            println!("{}", t);
        }
    }

    // Rejected claims with reasons
    let rejected: Vec<_> = analysis
        .claims
        .iter()
        .filter(|c| !analysis.recommended_world.contains(&c.id))
        .collect();
    if !rejected.is_empty() {
        println!("\nREJECTED CLAIMS:");
        for claim in rejected {
            let mut reasons = Vec::new();

            // Check for hard logic conflicts
            let logic_blockers: Vec<_> = analysis
                .conflicts
                .iter()
                .filter(|c| {
                    c.kind == ConflictKind::Logic
                        && c.severity > 0.8
                        && (c.claim_a == claim.id || c.claim_b == claim.id)
                        && analysis
                            .recommended_world
                            .contains(&if c.claim_a == claim.id {
                                c.claim_b
                            } else {
                                c.claim_a
                            })
                })
                .collect();
            if !logic_blockers.is_empty() {
                reasons.push("hard logic conflict with accepted claim".to_string());
            }

            // Check for unbalanced ethical harm
            let min_ethic = claim
                .tokens
                .iter()
                .map(|t| t.ethic)
                .fold(f32::INFINITY, f32::min);
            let max_ethic = claim
                .tokens
                .iter()
                .map(|t| t.ethic)
                .fold(f32::NEG_INFINITY, f32::max);
            if min_ethic < -0.6 && max_ethic < 0.6 {
                reasons.push("severe unbalanced ethical harm".to_string());
            }

            // Check for low score (LLM or local)
            let total_token_score: f32 = claim
                .tokens
                .iter()
                .map(|t| t.fact + t.logic + t.ethic + t.outcome)
                .sum();
            let llm_penalty = claim.llm_fact_score.map_or(0.0, |s| s * 0.3);
            if total_token_score + llm_penalty < -1.0 {
                reasons.push("strongly negative combined score".to_string());
            }

            if reasons.is_empty() {
                reasons.push("suboptimal for maximizing world coherence".to_string());
            }

            println!("  #{}: {} -> {}", claim.id, claim.text, reasons.join(", "));
        }
    }

    println!("\nTOTAL SCORE: {:.3}", analysis.score);
    println!("\n=========================================\n");
}

pub fn print_json(analysis: &Analysis) {
    match serde_json::to_string_pretty(analysis) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("JSON serialization error: {}", e),
    }
}
