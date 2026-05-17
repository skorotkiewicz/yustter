use crate::types::{Claim, Conflict, ConflictKind, ResolutionHint};

pub struct ConflictDetector;

impl ConflictDetector {
    pub fn detect(claims: &[Claim]) -> Vec<Conflict> {
        let mut conflicts = Vec::new();
        for i in 0..claims.len() {
            for j in (i + 1)..claims.len() {
                if let Some(c) = Self::check_pair(&claims[i], &claims[j]) {
                    conflicts.push(c);
                }
            }
        }
        conflicts
    }

    fn check_pair(a: &Claim, b: &Claim) -> Option<Conflict> {
        let a_lower = a.text.to_lowercase();
        let b_lower = b.text.to_lowercase();

        // Direct negation conflict
        if Self::is_direct_negation(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Logic,
                severity: 0.95,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Universal vs existential clash
        if Self::has_quantifier_clash(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Logic,
                severity: 0.85,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Policy opposition: never vs sometimes, any vs some
        if let Some(sev) = Self::policy_opposition(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Logic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Ethical harm vs benefit on same entity
        if let Some(sev) = Self::ethical_conflict_score(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Ethic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Factual inconsistency heuristic: "X is Y" vs "X is not Y"
        if Self::factual_inconsistency(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Fact,
                severity: 0.8,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Outcome conflict: profit vs loss on same topic
        if Self::outcome_conflict(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Outcome,
                severity: 0.7,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Semantic opposition: truth vs lying, help vs harm, etc.
        if let Some(sev) = Self::semantic_opposition(&a_lower, &b_lower) {
            return Some(Conflict {
                kind: ConflictKind::Logic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        None
    }

    fn is_direct_negation(a: &str, b: &str) -> bool {
        let negators = ["not ", "never ", "no ", "none ", "nothing "];
        for neg in &negators {
            if a.contains(*neg)
                && !b.contains(*neg)
                && Self::strip_negation(a) == Self::strip_negation(b)
            {
                return true;
            }
            if b.contains(*neg)
                && !a.contains(*neg)
                && Self::strip_negation(a) == Self::strip_negation(b)
            {
                return true;
            }
        }
        false
    }

    fn strip_negation(text: &str) -> String {
        let mut s = text.to_string();
        for neg in &[
            "not ", "never ", "no ", "none ", "nothing ", "n't ", "isn't ", "aren't ", "wasn't ",
            "weren't ",
        ] {
            s = s.replace(neg, "");
        }
        s.trim().to_string()
    }

    fn has_quantifier_clash(a: &str, b: &str) -> bool {
        let universal = ["all ", "every ", "everyone ", "always "];
        let existential = ["some ", "someone ", "maybe ", "sometimes "];
        let a_has_uni = universal.iter().any(|q| a.contains(q));
        let b_has_exi = existential.iter().any(|q| b.contains(q));
        let a_has_exi = existential.iter().any(|q| a.contains(q));
        let b_has_uni = universal.iter().any(|q| b.contains(q));

        let shared_topic = Self::shared_topic(a, b);
        (a_has_uni && b_has_exi && shared_topic) || (a_has_exi && b_has_uni && shared_topic)
    }

    fn shared_topic(a: &str, b: &str) -> bool {
        let words_a: Vec<_> = a.split_whitespace().collect();
        let words_b: Vec<_> = b.split_whitespace().collect();
        words_a
            .iter()
            .any(|wa| words_b.iter().any(|wb| wa == wb && wa.len() >= 3))
    }

    fn ethical_conflict_score(a: &str, b: &str) -> Option<f32> {
        let harms = ["harm", "kill", "steal", "lie", "hurt", "damage", "destroy"];
        let benefits = ["help", "save", "heal", "protect", "benefit", "improve"];

        let a_harm = harms.iter().any(|h| a.contains(h));
        let b_benefit = benefits.iter().any(|b_| b.contains(b_));
        let a_benefit = benefits.iter().any(|b_| a.contains(b_));
        let b_harm = harms.iter().any(|h| b.contains(h));

        if (a_harm && b_benefit || a_benefit && b_harm) && Self::shared_topic(a, b) {
            Some(0.9)
        } else {
            None
        }
    }

    fn factual_inconsistency(a: &str, b: &str) -> bool {
        let mut a_stripped = Self::strip_negation(a);
        let mut b_stripped = Self::strip_negation(b);
        // Remove "is/are/was/were" for comparison
        for cop in &[" is ", " are ", " was ", " were "] {
            a_stripped = a_stripped.replace(cop, " ");
            b_stripped = b_stripped.replace(cop, " ");
        }
        let diff = a != b && a_stripped.trim() == b_stripped.trim();
        diff && (a.contains("not") || b.contains("not"))
    }

    fn outcome_conflict(a: &str, b: &str) -> bool {
        let positives = ["profit", "gain", "win", "success", "growth"];
        let negatives = [
            "loss",
            "fail",
            "lose",
            "decline",
            "debt",
            "exploitation",
            "suffering",
            "damage",
        ];
        let a_pos = positives.iter().any(|p| a.contains(p));
        let b_neg = negatives.iter().any(|n| b.contains(n));
        let a_neg = negatives.iter().any(|n| a.contains(n));
        let b_pos = positives.iter().any(|p| b.contains(p));
        (a_pos && b_neg || a_neg && b_pos) && Self::shared_topic(a, b)
    }

    fn policy_opposition(a: &str, b: &str) -> Option<f32> {
        let absolutes = [
            "never ", "always ", "none ", "no ", "all ", "every ", "any ",
        ];
        let moderates = [
            "sometimes ",
            "maybe ",
            "some ",
            "occasionally ",
            "partially ",
        ];
        let a_abs = absolutes.iter().any(|w| a.contains(w));
        let b_mod = moderates.iter().any(|w| b.contains(w));
        let a_mod = moderates.iter().any(|w| a.contains(w));
        let b_abs = absolutes.iter().any(|w| b.contains(w));
        if (a_abs && b_mod || a_mod && b_abs) && Self::shared_topic(a, b) {
            Some(0.88)
        } else {
            None
        }
    }

    fn semantic_opposition(a: &str, b: &str) -> Option<f32> {
        let oppositions: &[(&[&str], &[&str], f32)] = &[
            (
                &["truth", "honest", "honesty"],
                &["lie", "lying", "deception"],
                0.9,
            ),
            (
                &["help", "save", "protect"],
                &["harm", "kill", "hurt", "damage"],
                0.85,
            ),
            (
                &["fair", "just", "justice"],
                &["unfair", "corrupt", "cheat"],
                0.8,
            ),
            (&["safe", "secure"], &["dangerous", "risk", "threat"], 0.75),
        ];

        for (pos_set, neg_set, severity) in oppositions {
            let a_has_pos = pos_set.iter().any(|w| a.contains(w));
            let b_has_neg = neg_set.iter().any(|w| b.contains(w));
            let a_has_neg = neg_set.iter().any(|w| a.contains(w));
            let b_has_pos = pos_set.iter().any(|w| b.contains(w));
            if (a_has_pos && b_has_neg || a_has_neg && b_has_pos) && Self::shared_topic(a, b) {
                return Some(*severity);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Claim;

    fn make_claim(id: usize, text: &str) -> Claim {
        Claim {
            id,
            text: text.to_string(),
            tokens: vec![],
            truth_value: None,
            llm_fact_score: None,
        }
    }

    #[test]
    fn detects_quantifier_clash() {
        let a = make_claim(0, "All humans are mortal");
        let b = make_claim(1, "Some humans are not mortal");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_some());
        assert_eq!(c.as_ref().unwrap().kind, ConflictKind::Logic);
    }

    #[test]
    fn detects_semantic_opposition() {
        let a = make_claim(0, "The truth matters");
        let b = make_claim(1, "The lie is acceptable");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_some());
        assert_eq!(c.as_ref().unwrap().kind, ConflictKind::Logic);
        assert!(c.as_ref().unwrap().severity > 0.8);
    }

    #[test]
    fn detects_ethical_conflict() {
        let a = make_claim(0, "We should help others");
        let b = make_claim(1, "We should harm others");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_some());
        assert_eq!(c.as_ref().unwrap().kind, ConflictKind::Ethic);
    }

    #[test]
    fn no_conflict_on_unrelated_claims() {
        let a = make_claim(0, "The sky is blue");
        let b = make_claim(1, "Water is wet");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_none());
    }

    #[test]
    fn detects_policy_opposition() {
        let a = make_claim(0, "We should never use AI for surveillance");
        let b = make_claim(1, "Governments sometimes use AI to protect citizens");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_some());
        assert_eq!(c.as_ref().unwrap().kind, ConflictKind::Logic);
        assert!((c.as_ref().unwrap().severity - 0.88).abs() < 0.01);
    }

    #[test]
    fn detects_outcome_exploitation_conflict() {
        let a = make_claim(0, "Profit justifies any technology");
        let b = make_claim(1, "Profit causes exploitation");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_some());
        assert_eq!(c.as_ref().unwrap().kind, ConflictKind::Outcome);
    }

    #[test]
    fn no_false_semantic_opposition_across_topics() {
        let a = make_claim(0, "Governments sometimes use AI to protect citizens");
        let b = make_claim(1, "All surveillance is harmful");
        let c = ConflictDetector::check_pair(&a, &b);
        // Should NOT match semantic opposition (protect vs harmful) because topics differ
        assert!(
            c.is_none() || c.as_ref().unwrap().kind != ConflictKind::Logic,
            "Expected no logic conflict from semantic opposition across unrelated topics"
        );
    }
}
