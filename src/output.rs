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

    println!("\nTOTAL SCORE: {:.3}", analysis.score);
    println!("\n=========================================\n");
}

pub fn print_json(analysis: &Analysis) {
    match serde_json::to_string_pretty(analysis) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("JSON serialization error: {}", e),
    }
}
