use serde::Deserialize;

#[derive(Debug, Deserialize, Default, Clone)]
pub struct Lexicon {
    #[serde(default)]
    pub words: Vec<LexiconWord>,
    #[serde(default)]
    #[allow(dead_code)]
    pub patterns: Vec<PatternEntry>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct LexiconWord {
    pub key: String,
    pub fact: Option<f32>,
    pub logic: Option<f32>,
    pub ethic: Option<f32>,
    pub outcome: Option<f32>,
    #[allow(dead_code)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[allow(dead_code)]
pub struct PatternEntry {
    pub regex: String,
    pub fact: Option<f32>,
    pub logic: Option<f32>,
    pub ethic: Option<f32>,
    pub outcome: Option<f32>,
    #[allow(dead_code)]
    pub tags: Vec<String>,
}

impl Lexicon {
    pub fn load(data: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(data)
    }

    pub fn lookup(&self, word: &str) -> Option<&LexiconWord> {
        self.words.iter().find(|w| w.key.eq_ignore_ascii_case(word))
    }

    #[allow(dead_code)]
    pub fn match_patterns(&self, text: &str) -> Vec<&PatternEntry> {
        self.patterns
            .iter()
            .filter(|p| {
                regex::Regex::new(&p.regex)
                    .ok()
                    .map(|r| r.is_match(text))
                    .unwrap_or(false)
            })
            .collect()
    }

    pub fn default() -> Self {
        let raw = include_str!("../data/default_lexicon.toml");
        Self::load(raw).unwrap_or_default()
    }
}
