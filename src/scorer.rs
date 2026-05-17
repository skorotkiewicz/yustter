use crate::lexicon::Lexicon;
use crate::types::TokenScore;

pub struct Scorer<'a> {
    lexicon: &'a Lexicon,
}

impl<'a> Scorer<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }

    pub fn score_tokens(&self, tokens: &[String]) -> Vec<TokenScore> {
        tokens
            .iter()
            .map(|token| self.score_single(token))
            .collect()
    }

    fn score_single(&self, token: &str) -> TokenScore {
        let mut fact = 0.0f32;
        let mut logic = 0.0f32;
        let mut ethic = 0.0f32;
        let mut outcome = 0.0f32;
        let mut count = 0usize;

        if let Some(entry) = self.lexicon.lookup(token) {
            if let Some(v) = entry.fact {
                fact += v;
            }
            if let Some(v) = entry.logic {
                logic += v;
            }
            if let Some(v) = entry.ethic {
                ethic += v;
            }
            if let Some(v) = entry.outcome {
                outcome += v;
            }
            count += 1;
        }

        // Average if multiple matches, otherwise neutral (0)
        let avg = |sum: f32, cnt: usize| if cnt > 0 { sum / cnt as f32 } else { 0.0 };
        let fact = avg(fact, count);
        let logic = avg(logic, count);
        let ethic = avg(ethic, count);
        let outcome = avg(outcome, count);

        let max_dim = fact
            .abs()
            .max(logic.abs())
            .max(ethic.abs())
            .max(outcome.abs());
        let ambiguity = 1.0 - max_dim;

        TokenScore {
            token: token.to_string(),
            fact,
            logic,
            ethic,
            outcome,
            ambiguity,
        }
    }

    #[allow(dead_code)]
    pub fn score_text(&self, text: &str) -> Vec<TokenScore> {
        let tokens: Vec<String> = text
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase())
            .filter(|w| !w.is_empty())
            .collect();
        self.score_tokens(&tokens)
    }
}
