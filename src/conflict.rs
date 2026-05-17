use crate::types::{Claim, Conflict, ConflictKind, ResolutionHint};

pub struct ConflictDetector;

impl ConflictDetector {
    pub fn detect(claims: &[Claim]) -> Vec<Conflict> {
        let mut conflicts = Vec::new();
        for i in 0..claims.len() {
            for j in (i + 1)..claims.len() {
                conflicts.extend(Self::check_pair(&claims[i], &claims[j]));
            }
        }
        conflicts
    }

    fn check_pair(a: &Claim, b: &Claim) -> Vec<Conflict> {
        let a_raw = a.text.to_lowercase();
        let b_raw = b.text.to_lowercase();
        let a_lower = Self::strip_punctuation(&a_raw);
        let b_lower = Self::strip_punctuation(&b_raw);

        let mut conflicts = Vec::new();

        // Direct negation conflict
        if Self::is_direct_negation(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Logic,
                severity: 0.95,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Universal vs existential clash
        if Self::has_quantifier_clash(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Logic,
                severity: 0.85,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Policy opposition: never vs sometimes, any vs some
        if let Some(sev) = Self::policy_opposition(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Logic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Ethical harm vs benefit on same entity
        if let Some(sev) = Self::ethical_conflict_score(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Ethic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Factual inconsistency heuristic: "X is Y" vs "X is not Y"
        if Self::factual_inconsistency(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Fact,
                severity: 0.8,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        // Outcome conflict: profit vs loss on same topic
        if Self::outcome_conflict(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Outcome,
                severity: 0.7,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::Reframe,
            });
        }

        // Semantic opposition: truth vs lying, help vs harm, etc.
        if let Some(sev) = Self::semantic_opposition(&a_lower, &b_lower) {
            conflicts.push(Conflict {
                kind: ConflictKind::Logic,
                severity: sev,
                claim_a: a.id,
                claim_b: b.id,
                resolution: ResolutionHint::NeedsExternalCheck,
            });
        }

        conflicts
    }

    fn strip_punctuation(text: &str) -> String {
        let cleaned: String = text
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c.is_whitespace() || c == '\'' {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn words(text: &str) -> Vec<&str> {
        text.split_whitespace().collect()
    }

    fn contains_word(text: &str, word: &str) -> bool {
        Self::words(text).contains(&word)
    }

    fn is_direct_negation(a: &str, b: &str) -> bool {
        let negators = ["not", "never", "no", "none", "nothing"];
        for neg in &negators {
            if Self::contains_word(a, neg)
                && !Self::contains_word(b, neg)
                && Self::strip_negation(a) == Self::strip_negation(b)
            {
                return true;
            }
            if Self::contains_word(b, neg)
                && !Self::contains_word(a, neg)
                && Self::strip_negation(a) == Self::strip_negation(b)
            {
                return true;
            }
        }
        false
    }

    fn strip_negation(text: &str) -> String {
        let mut tokens: Vec<&str> = text.split_whitespace().collect();
        let negators = ["not", "never", "no", "none", "nothing", "n't"];
        tokens.retain(|t| {
            let lower = t.to_lowercase();
            !negators.iter().any(|n| lower == *n || lower.ends_with(*n))
        });
        tokens.join(" ")
    }

    fn has_quantifier_clash(a: &str, b: &str) -> bool {
        let universal = ["all", "every", "everyone", "always"];
        let existential = ["some", "someone", "maybe", "sometimes"];
        let a_has_uni = universal.iter().any(|q| Self::contains_word(a, q));
        let b_has_exi = existential.iter().any(|q| Self::contains_word(b, q));
        let a_has_exi = existential.iter().any(|q| Self::contains_word(a, q));
        let b_has_uni = universal.iter().any(|q| Self::contains_word(b, q));

        let shared_topic = Self::shared_topic(a, b);
        (a_has_uni && b_has_exi && shared_topic) || (a_has_exi && b_has_uni && shared_topic)
    }

    fn shared_topic(a: &str, b: &str) -> bool {
        let words_a: Vec<_> = Self::words(a);
        let words_b: Vec<_> = Self::words(b);
        words_a
            .iter()
            .any(|wa| words_b.iter().any(|wb| wa == wb && wa.len() >= 3))
    }

    fn ethical_conflict_score(a: &str, b: &str) -> Option<f32> {
        let harms = ["harm", "kill", "steal", "lie", "hurt", "damage", "destroy"];
        let benefits = ["help", "save", "heal", "protect", "benefit", "improve"];

        let a_harm = harms.iter().any(|h| Self::contains_word(a, h));
        let b_benefit = benefits.iter().any(|b_| Self::contains_word(b, b_));
        let a_benefit = benefits.iter().any(|b_| Self::contains_word(a, b_));
        let b_harm = harms.iter().any(|h| Self::contains_word(b, h));

        if (a_harm && b_benefit || a_benefit && b_harm) && Self::shared_topic(a, b) {
            Some(0.9)
        } else {
            None
        }
    }

    fn factual_inconsistency(a: &str, b: &str) -> bool {
        let a_stripped = Self::strip_negation(a);
        let b_stripped = Self::strip_negation(b);

        // Remove copula words for comparison
        let copulas = ["is", "are", "was", "were"];
        let a_words: Vec<&str> = a_stripped
            .split_whitespace()
            .filter(|w| !copulas.contains(w))
            .collect();
        let b_words: Vec<&str> = b_stripped
            .split_whitespace()
            .filter(|w| !copulas.contains(w))
            .collect();

        let a_clean = a_words.join(" ");
        let b_clean = b_words.join(" ");
        let diff = a != b && a_clean == b_clean;

        // Check if either had negation stripped (handles contractions like "isn't")
        let a_had_neg = a_stripped != a;
        let b_had_neg = b_stripped != b;
        diff && (a_had_neg || b_had_neg)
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
        let a_pos = positives.iter().any(|p| Self::contains_word(a, p));
        let b_neg = negatives.iter().any(|n| Self::contains_word(b, n));
        let a_neg = negatives.iter().any(|n| Self::contains_word(a, n));
        let b_pos = positives.iter().any(|p| Self::contains_word(b, p));
        (a_pos && b_neg || a_neg && b_pos) && Self::shared_topic(a, b)
    }

    fn policy_opposition(a: &str, b: &str) -> Option<f32> {
        // Note: quantifiers (all/every/some) are handled by has_quantifier_clash.
        // This detector covers policy-level absolutes only.
        let absolutes = ["never", "always", "none", "no", "any"];
        let moderates = ["sometimes", "maybe", "occasionally", "partially"];
        let a_abs = absolutes.iter().any(|w| Self::contains_word(a, w));
        let b_mod = moderates.iter().any(|w| Self::contains_word(b, w));
        let a_mod = moderates.iter().any(|w| Self::contains_word(a, w));
        let b_abs = absolutes.iter().any(|w| Self::contains_word(b, w));

        // Absolute vs moderate
        if (a_abs && b_mod || a_mod && b_abs) && Self::shared_topic(a, b) {
            return Some(0.88);
        }

        // Contradictory absolutes: never vs always
        let a_never = Self::contains_word(a, "never");
        let b_always = Self::contains_word(b, "always");
        let a_always = Self::contains_word(a, "always");
        let b_never = Self::contains_word(b, "never");
        if (a_never && b_always || a_always && b_never) && Self::shared_topic(a, b) {
            return Some(0.92);
        }

        let a_none = Self::contains_word(a, "none") || Self::contains_word(a, "no");
        let b_any = Self::contains_word(b, "any");
        let a_any = Self::contains_word(a, "any");
        let b_none = Self::contains_word(b, "none") || Self::contains_word(b, "no");
        if (a_none && b_any || a_any && b_none) && Self::shared_topic(a, b) {
            return Some(0.90);
        }

        None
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
            let a_has_pos = pos_set.iter().any(|w| Self::contains_word(a, w));
            let b_has_neg = neg_set.iter().any(|w| Self::contains_word(b, w));
            let a_has_neg = neg_set.iter().any(|w| Self::contains_word(a, w));
            let b_has_pos = pos_set.iter().any(|w| Self::contains_word(b, w));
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
        assert!(!c.is_empty());
        assert_eq!(c[0].kind, ConflictKind::Logic);
    }

    #[test]
    fn detects_semantic_opposition() {
        let a = make_claim(0, "The truth matters");
        let b = make_claim(1, "The lie is acceptable");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(!c.is_empty());
        assert_eq!(c[0].kind, ConflictKind::Logic);
        assert!(c[0].severity > 0.8);
    }

    #[test]
    fn detects_ethical_conflict() {
        let a = make_claim(0, "We should help others");
        let b = make_claim(1, "We should harm others");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(!c.is_empty());
        assert_eq!(c[0].kind, ConflictKind::Ethic);
    }

    #[test]
    fn no_conflict_on_unrelated_claims() {
        let a = make_claim(0, "The sky is blue");
        let b = make_claim(1, "Water is wet");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(c.is_empty());
    }

    #[test]
    fn detects_policy_opposition() {
        let a = make_claim(0, "We should never use AI for surveillance");
        let b = make_claim(1, "Governments sometimes use AI to protect citizens");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(!c.is_empty());
        assert_eq!(c[0].kind, ConflictKind::Logic);
        assert!((c[0].severity - 0.88).abs() < 0.01);
    }

    #[test]
    fn detects_outcome_exploitation_conflict() {
        let a = make_claim(0, "Profit justifies any technology");
        let b = make_claim(1, "Profit causes exploitation");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(!c.is_empty());
        assert_eq!(c[0].kind, ConflictKind::Outcome);
    }

    #[test]
    fn no_false_semantic_opposition_across_topics() {
        let a = make_claim(0, "Governments sometimes use AI to protect citizens");
        let b = make_claim(1, "All surveillance is harmful");
        let c = ConflictDetector::check_pair(&a, &b);
        // Should NOT match semantic opposition (protect vs harmful) because topics differ
        let logic_conflicts: Vec<_> = c.iter().filter(|x| x.kind == ConflictKind::Logic).collect();
        assert!(
            logic_conflicts.is_empty(),
            "Expected no logic conflict from semantic opposition across unrelated topics"
        );
    }

    #[test]
    fn detects_never_end_of_sentence() {
        let a = make_claim(0, "We should never help");
        let b = make_claim(1, "We should always help");
        let c = ConflictDetector::check_pair(&a, &b);
        let policy: Vec<_> = c
            .iter()
            .filter(|x| x.kind == ConflictKind::Logic && x.severity > 0.8)
            .collect();
        assert!(
            !policy.is_empty(),
            "Expected policy opposition between never and always"
        );
    }

    #[test]
    fn detects_multiple_conflicts_on_same_pair() {
        // "We should always help others" vs "We should never harm others"
        // Should trigger BOTH policy opposition (always vs never) AND ethical conflict (help vs harm)
        let a = make_claim(0, "We should always help others");
        let b = make_claim(1, "We should never harm others");
        let c = ConflictDetector::check_pair(&a, &b);
        assert!(
            c.len() >= 2,
            "Expected multiple conflict types for the same pair, got {}",
            c.len()
        );
        let has_policy = c
            .iter()
            .any(|x| x.kind == ConflictKind::Logic && x.severity > 0.9);
        let has_ethic = c.iter().any(|x| x.kind == ConflictKind::Ethic);
        assert!(has_policy, "Expected policy opposition");
        assert!(has_ethic, "Expected ethical conflict");
    }

    #[test]
    fn detects_contradiction_with_contractions() {
        let a = make_claim(0, "AI is dangerous");
        let b = make_claim(1, "AI isn't dangerous");
        let c = ConflictDetector::check_pair(&a, &b);
        let has_fact = c.iter().any(|x| x.kind == ConflictKind::Fact);
        assert!(
            has_fact,
            "Expected factual inconsistency for 'is' vs 'isn't'"
        );
    }
}
