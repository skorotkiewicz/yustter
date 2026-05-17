use crate::types::{Analysis, Claim, Conflict, ConflictKind};
use std::collections::HashSet;

pub struct Solver;

impl Solver {
    pub fn solve(claims: Vec<Claim>, conflicts: &[Conflict]) -> Analysis {
        let mut best_world: Vec<usize> = Vec::new();
        let mut best_score: f32 = f32::NEG_INFINITY;

        let claim_ids: Vec<usize> = claims.iter().map(|c| c.id).collect();
        let logic_conflicts: Vec<&Conflict> = conflicts
            .iter()
            .filter(|c| c.kind == ConflictKind::Logic && c.severity > 0.8)
            .collect();

        let full_conflicts: Vec<Conflict> = conflicts.to_vec();

        Self::backtrack(
            &claims,
            &logic_conflicts,
            &full_conflicts,
            &mut Vec::new(),
            &claim_ids,
            0,
            &mut best_world,
            &mut best_score,
        );

        let score = if best_world.is_empty() {
            0.0
        } else {
            Self::world_score(&claims, &best_world, &full_conflicts)
        };

        Analysis {
            claims,
            conflicts: full_conflicts,
            recommended_world: best_world,
            score,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn backtrack(
        claims: &[Claim],
        logic_conflicts: &[&Conflict],
        all_conflicts: &[Conflict],
        current: &mut Vec<usize>,
        remaining: &[usize],
        idx: usize,
        best_world: &mut Vec<usize>,
        best_score: &mut f32,
    ) {
        if idx == remaining.len() {
            let score = Self::world_score(claims, current, all_conflicts);
            if score > *best_score {
                *best_score = score;
                *best_world = current.clone();
            }
            return;
        }

        let cid = remaining[idx];
        // Hard logic conflict check
        let mut can_accept = !logic_conflicts.iter().any(|conf| {
            (conf.claim_a == cid && current.contains(&conf.claim_b))
                || (conf.claim_b == cid && current.contains(&conf.claim_a))
        });

        // Hard ethical constraint: reject claims with severe unbalanced harm
        if can_accept && let Some(claim) = claims.iter().find(|c| c.id == cid) {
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
                can_accept = false;
            }
        }

        if can_accept {
            current.push(cid);
            Self::backtrack(
                claims,
                logic_conflicts,
                all_conflicts,
                current,
                remaining,
                idx + 1,
                best_world,
                best_score,
            );
            current.pop();
        }

        // Try rejecting the claim
        Self::backtrack(
            claims,
            logic_conflicts,
            all_conflicts,
            current,
            remaining,
            idx + 1,
            best_world,
            best_score,
        );
    }

    fn world_score(claims: &[Claim], world: &[usize], conflicts: &[Conflict]) -> f32 {
        let world_set: HashSet<usize> = world.iter().copied().collect();
        let mut total = 0.0f32;

        // Base score from token dimensions (signed, so bad ethics subtract)
        for claim in claims {
            if world_set.contains(&claim.id) {
                for token in &claim.tokens {
                    total += token.fact + token.logic + token.ethic + token.outcome;
                }
                // Claim-level LLM fact score: independent dimension, no token contamination
                if let Some(llm) = claim.llm_fact_score {
                    total += llm;
                }
            } else {
                // Rejected claims: penalty for high ambiguity (wasted information)
                for token in &claim.tokens {
                    total -= token.ambiguity * 0.1;
                }
            }
        }

        // Conflict penalties within accepted world
        for conflict in conflicts {
            let a_in = world_set.contains(&conflict.claim_a);
            let b_in = world_set.contains(&conflict.claim_b);
            if a_in && b_in {
                total -= conflict.severity * 2.0;
            } else if a_in || b_in {
                // Partial resolution: small penalty for unresolved tension
                total -= conflict.severity * 0.3;
            }
        }

        total
    }
}
