use crate::types::{Analysis, Claim, Conflict, ConflictKind};
use std::collections::HashSet;

const LLM_WEIGHT: f32 = 0.3;
const ETHIC_HARD_THRESHOLD: f32 = -0.6;
const ETHIC_HARD_MAX: f32 = 0.6;
const CONFLICT_COEXIST_PENALTY: f32 = 2.0;
const CONFLICT_PARTIAL_PENALTY: f32 = 0.3;
const AMBIGUITY_PENALTY: f32 = 0.1;
const LOGIC_HARD_SEVERITY: f32 = 0.8;
#[allow(dead_code)]
const ETHIC_HARD_SEVERITY: f32 = 0.9;

pub struct Solver;

impl Solver {
    pub fn solve(claims: Vec<Claim>, conflicts: &[Conflict]) -> Analysis {
        #[cfg(feature = "z3solver")]
        {
            Self::solve_z3(claims, conflicts)
        }
        #[cfg(not(feature = "z3solver"))]
        {
            Self::solve_backtrack(claims, conflicts)
        }
    }

    #[cfg(feature = "z3solver")]
    fn solve_z3(claims: Vec<Claim>, conflicts: &[Conflict]) -> Analysis {
        const SCALE: i64 = 1000;

        let opt = z3::Optimize::new();

        let mut claim_vars: std::collections::HashMap<usize, z3::ast::Bool> =
            std::collections::HashMap::new();
        for claim in &claims {
            let var = z3::ast::Bool::new_const(format!("claim_{}", claim.id));
            claim_vars.insert(claim.id, var);
        }

        // 1. Hard logic conflicts
        for conflict in conflicts {
            if conflict.kind == ConflictKind::Logic && conflict.severity > LOGIC_HARD_SEVERITY {
                let a = claim_vars[&conflict.claim_a].clone();
                let b = claim_vars[&conflict.claim_b].clone();
                opt.assert(&(!a | !b));
            }
        }

        // 2. Hard ethic conflicts
        for conflict in conflicts {
            if conflict.kind == ConflictKind::Ethic && conflict.severity > ETHIC_HARD_SEVERITY {
                let a = claim_vars[&conflict.claim_a].clone();
                let b = claim_vars[&conflict.claim_b].clone();
                opt.assert(&(!a | !b));
            }
        }

        // 3. Ethical hard rejections
        for claim in &claims {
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
                opt.assert(&!claim_vars[&claim.id].clone());
            }
        }

        // Objective
        let mut objective = z3::ast::Int::from_i64(0);

        for claim in &claims {
            let var = claim_vars[&claim.id].clone();
            let token_sum: f32 = claim
                .tokens
                .iter()
                .map(|t| t.fact + t.logic + t.ethic + t.outcome)
                .sum();
            let llm = claim.llm_fact_score.unwrap_or(0.0) * LLM_WEIGHT;
            let gain = ((token_sum + llm) * SCALE as f32).round() as i64;
            let penalty = {
                let avg_ambiguity = if claim.tokens.is_empty() {
                    0.0
                } else {
                    claim.tokens.iter().map(|t| t.ambiguity).sum::<f32>()
                        / claim.tokens.len() as f32
                };
                (avg_ambiguity * AMBIGUITY_PENALTY * SCALE as f32).round() as i64
            };

            let gain_int = z3::ast::Int::from_i64(gain);
            let neg_penalty = z3::ast::Int::from_i64(-penalty);
            objective += var.ite(&gain_int, &neg_penalty);
        }

        for conflict in conflicts {
            let a = claim_vars[&conflict.claim_a].clone();
            let b = claim_vars[&conflict.claim_b].clone();
            let both = a & b;
            let pen = (conflict.severity * CONFLICT_COEXIST_PENALTY * SCALE as f32).round() as i64;
            let zero = z3::ast::Int::from_i64(0);
            objective -= both.ite(&z3::ast::Int::from_i64(pen), &zero);
        }

        for conflict in conflicts {
            let a = claim_vars[&conflict.claim_a].clone();
            let b = claim_vars[&conflict.claim_b].clone();
            let either = (a.clone() & !b.clone()) | (!a & b);
            let pen = (conflict.severity * CONFLICT_PARTIAL_PENALTY * SCALE as f32).round() as i64;
            let zero = z3::ast::Int::from_i64(0);
            objective -= either.ite(&z3::ast::Int::from_i64(pen), &zero);
        }

        opt.maximize(&objective);

        match opt.check(&[]) {
            z3::SatResult::Sat => {
                let model = opt.get_model().unwrap();
                let mut world = Vec::new();
                for claim in &claims {
                    let var = &claim_vars[&claim.id];
                    if let Some(v) = model.eval(var, true)
                        && v.as_bool().unwrap_or(false)
                    {
                        world.push(claim.id);
                    }
                }
                let score = Self::world_score(&claims, &world, conflicts);
                Analysis {
                    claims,
                    conflicts: conflicts.to_vec(),
                    recommended_world: world,
                    score,
                }
            }
            _ => Self::solve_backtrack(claims, conflicts),
        }
    }

    fn solve_backtrack(claims: Vec<Claim>, conflicts: &[Conflict]) -> Analysis {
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
        let mut can_accept = !logic_conflicts.iter().any(|conf| {
            (conf.claim_a == cid && current.contains(&conf.claim_b))
                || (conf.claim_b == cid && current.contains(&conf.claim_a))
        });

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

    pub fn world_score(claims: &[Claim], world: &[usize], conflicts: &[Conflict]) -> f32 {
        let world_set: HashSet<usize> = world.iter().copied().collect();
        let mut total = 0.0f32;

        for claim in claims {
            if world_set.contains(&claim.id) {
                for token in &claim.tokens {
                    total += token.fact + token.logic + token.ethic + token.outcome;
                }
                if let Some(llm) = claim.llm_fact_score {
                    total += llm * LLM_WEIGHT;
                }
            } else {
                let claim_ambiguity: f32 = if claim.tokens.is_empty() {
                    0.0
                } else {
                    claim.tokens.iter().map(|t| t.ambiguity).sum::<f32>()
                        / claim.tokens.len() as f32
                };
                total -= claim_ambiguity * AMBIGUITY_PENALTY;
            }
        }

        for conflict in conflicts {
            let a_in = world_set.contains(&conflict.claim_a);
            let b_in = world_set.contains(&conflict.claim_b);
            if a_in && b_in {
                total -= conflict.severity * CONFLICT_COEXIST_PENALTY;
            } else if a_in || b_in {
                total -= conflict.severity * CONFLICT_PARTIAL_PENALTY;
            }
        }

        total
    }
}
