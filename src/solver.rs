use crate::types::{Analysis, Claim, Conflict, ConflictKind};
use std::collections::HashSet;

const LLM_WEIGHT: f32 = 0.3;
const ETHIC_HARD_THRESHOLD: f32 = -0.6;
const ETHIC_HARD_MAX: f32 = 0.6;
const CONFLICT_COEXIST_PENALTY: f32 = 2.0;
const CONFLICT_PARTIAL_PENALTY: f32 = 0.3;
const AMBIGUITY_PENALTY: f32 = 0.1;
const LOGIC_HARD_SEVERITY: f32 = 0.8;

pub struct Solver;

impl Solver {
    pub fn solve(claims: Vec<Claim>, conflicts: &[Conflict]) -> Analysis {
        let mut best_world: Vec<usize> = Vec::new();
        let mut best_score: f32 = f32::NEG_INFINITY;

        let claim_ids: Vec<usize> = claims.iter().map(|c| c.id).collect();
        let claim_map: std::collections::HashMap<usize, &Claim> =
            claims.iter().map(|c| (c.id, c)).collect();

        let logic_conflicts: Vec<&Conflict> = conflicts
            .iter()
            .filter(|c| c.kind == ConflictKind::Logic && c.severity > LOGIC_HARD_SEVERITY)
            .collect();

        let full_conflicts: Vec<Conflict> = conflicts.to_vec();

        Self::backtrack(
            &claims,
            &claim_map,
            &logic_conflicts,
            &full_conflicts,
            &mut HashSet::new(),
            &claim_ids,
            0,
            &mut best_world,
            &mut best_score,
        );

        let score = if best_world.is_empty() {
            Self::world_score(&claims, &[], &full_conflicts)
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
        claim_map: &std::collections::HashMap<usize, &Claim>,
        logic_conflicts: &[&Conflict],
        all_conflicts: &[Conflict],
        current: &mut HashSet<usize>,
        remaining: &[usize],
        idx: usize,
        best_world: &mut Vec<usize>,
        best_score: &mut f32,
    ) {
        if idx == remaining.len() {
            let current_vec: Vec<usize> = current.iter().copied().collect();
            let score = Self::world_score(claims, &current_vec, all_conflicts);
            if score > *best_score {
                *best_score = score;
                *best_world = current_vec;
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
        if can_accept && let Some(claim) = claim_map.get(&cid) {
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
            if min_ethic < ETHIC_HARD_THRESHOLD && max_ethic < ETHIC_HARD_MAX {
                can_accept = false;
            }
        }

        if can_accept {
            current.insert(cid);
            Self::backtrack(
                claims,
                claim_map,
                logic_conflicts,
                all_conflicts,
                current,
                remaining,
                idx + 1,
                best_world,
                best_score,
            );
            current.remove(&cid);
        }

        // Try rejecting the claim
        Self::backtrack(
            claims,
            claim_map,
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
                // Claim-level LLM fact score: weighted independent dimension
                if let Some(llm) = claim.llm_fact_score {
                    total += llm * LLM_WEIGHT;
                }
            } else {
                // Rejected claims: penalty for high ambiguity (wasted information)
                let claim_ambiguity: f32 = claim.tokens.iter().map(|t| t.ambiguity).sum::<f32>()
                    / claim.tokens.len().max(1) as f32;
                total -= claim_ambiguity * AMBIGUITY_PENALTY;
            }
        }

        // Conflict penalties within accepted world
        for conflict in conflicts {
            let a_in = world_set.contains(&conflict.claim_a);
            let b_in = world_set.contains(&conflict.claim_b);
            if a_in && b_in {
                total -= conflict.severity * CONFLICT_COEXIST_PENALTY;
            } else if a_in || b_in {
                // Partial resolution: small penalty for unresolved tension
                total -= conflict.severity * CONFLICT_PARTIAL_PENALTY;
            }
        }

        total
    }
}
