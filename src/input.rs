use regex::Regex;
use unicode_segmentation::UnicodeSegmentation;

pub struct Segmenter;

impl Segmenter {
    pub fn sentences(text: &str) -> Vec<String> {
        let re = Regex::new(r"[.!?]+\s+").unwrap();
        re.split(text)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn tokens(sentence: &str) -> Vec<String> {
        sentence.unicode_words().map(|w| w.to_lowercase()).collect()
    }
}

#[allow(dead_code)]
pub fn normalize(text: &str) -> String {
    text.trim().to_string()
}
