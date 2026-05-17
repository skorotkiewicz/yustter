use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenScore {
    pub token: String,
    pub fact: f32,
    pub logic: f32,
    pub ethic: f32,
    pub outcome: f32,
    pub ambiguity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claim {
    pub id: usize,
    pub text: String,
    pub tokens: Vec<TokenScore>,
    pub truth_value: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_fact_score: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictKind {
    Logic,
    Ethic,
    Fact,
    Outcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResolutionHint {
    RejectA,
    RejectB,
    Reframe,
    NeedsExternalCheck,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub kind: ConflictKind,
    pub severity: f32,
    pub claim_a: usize,
    pub claim_b: usize,
    pub resolution: ResolutionHint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub claims: Vec<Claim>,
    pub conflicts: Vec<Conflict>,
    pub recommended_world: Vec<usize>,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub claim: String,
    pub context: String,
    pub ask: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmResponse {
    pub score: f32,
    pub confidence: f32,
    pub explanation: String,
}
