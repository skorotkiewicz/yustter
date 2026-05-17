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
        let (fact, logic, ethic, outcome) = if let Some(entry) = self.lexicon.lookup(token) {
            (
                entry.fact.unwrap_or(0.0),
                entry.logic.unwrap_or(0.0),
                entry.ethic.unwrap_or(0.0),
                entry.outcome.unwrap_or(0.0),
            )
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };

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
