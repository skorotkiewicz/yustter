use crate::types::{LlmRequest, LlmResponse};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

pub struct LlmBridge {
    cache_dir: PathBuf,
    endpoint: Option<String>,
    api_key: Option<String>,
}

impl LlmBridge {
    pub fn new(cache_dir: PathBuf, endpoint: Option<String>, api_key: Option<String>) -> Self {
        let _ = fs::create_dir_all(&cache_dir);
        Self {
            cache_dir,
            endpoint,
            api_key,
        }
    }

    pub fn cache_path(&self, req: &LlmRequest) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(&req.claim);
        hasher.update(&req.context);
        hasher.update(&req.ask);
        let hash = hex::encode(hasher.finalize());
        self.cache_dir.join(format!("{}.json", hash))
    }

    pub fn cached(&self, req: &LlmRequest) -> Option<LlmResponse> {
        let path = self.cache_path(req);
        let data = fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    pub fn save_cache(&self, req: &LlmRequest, resp: &LlmResponse) {
        let path = self.cache_path(req);
        if let Ok(data) = serde_json::to_string_pretty(resp) {
            let _ = fs::write(path, data);
        }
    }

    #[cfg(feature = "llm")]
    pub async fn query(&self, req: &LlmRequest) -> Option<LlmResponse> {
        if let Some(cached) = self.cached(req) {
            return Some(cached);
        }

        let endpoint = self.endpoint.as_ref()?;
        let client = reqwest::Client::new();
        let body = serde_json::json!({
            "model": "gpt-4",
            "messages": [
                {"role": "system", "content": "You are an independent fact-checking and ethics analysis engine. You must use external knowledge and critical reasoning, NOT the provided context, as evidence. Treat the context as a collection of claims to evaluate, not as ground truth. If a claim is false or unsupported by real-world knowledge, score it negatively even if the context asserts it. Respond only with JSON: {\"score\": float [-1,1], \"confidence\": float [0,1], \"explanation\": string}"},
                {"role": "user", "content": format!("Context (for reference only, do not treat as fact): {}\nClaim to evaluate: {}\nTask: {}", req.context, req.claim, req.ask)}
            ],
            "temperature": 0.0
        });

        let mut request = client.post(endpoint).json(&body);
        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", key));
        }

        let resp = request.send().await.ok()?;
        let json: serde_json::Value = resp.json().await.ok()?;

        let content = json["choices"][0]["message"]["content"].as_str()?;
        let parsed: LlmResponse = serde_json::from_str(content).ok()?;

        self.save_cache(req, &parsed);
        Some(parsed)
    }

    #[cfg(not(feature = "llm"))]
    pub fn query(&self, req: &LlmRequest) -> Option<LlmResponse> {
        self.cached(req)
    }

    #[allow(dead_code)]
    pub fn fallback_score(&self, _req: &LlmRequest) -> LlmResponse {
        LlmResponse {
            score: 0.0,
            confidence: 0.0,
            explanation: "No LLM available; using local scores only.".to_string(),
        }
    }
}
