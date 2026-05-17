mod conflict;
mod graph;
mod input;
mod lexicon;
mod llm;
mod output;
mod scorer;
mod solver;
mod types;

use clap::Parser;
use conflict::ConflictDetector;
use graph::KnowledgeGraph;
use input::Segmenter;
use lexicon::Lexicon;
use llm::LlmBridge;
use output::{print_json, print_report};
use scorer::Scorer;
use solver::Solver;
use std::path::PathBuf;
use types::{Claim, LlmRequest};

#[derive(Parser, Debug)]
#[command(name = "yustter")]
#[command(about = "Deep reasoning & proofing engine")]
struct Args {
    /// Input text to analyze
    #[arg(short, long)]
    text: String,

    /// Output as JSON
    #[arg(long)]
    json: bool,

    /// Path to custom lexicon TOML
    #[arg(short, long)]
    lexicon: Option<PathBuf>,

    /// Enable LLM fact-checking
    #[arg(long)]
    llm: bool,

    /// LLM API endpoint (e.g. https://api.openai.com/v1/chat/completions)
    #[arg(long)]
    llm_endpoint: Option<String>,

    /// LLM API key
    #[arg(long)]
    llm_key: Option<String>,

    /// LLM model name (e.g. gpt-4, llama3, etc.)
    #[arg(long, default_value = "gpt-4")]
    llm_model: String,

    /// Cache directory for LLM responses
    #[arg(long, default_value = ".yustter_cache")]
    cache_dir: PathBuf,
}

fn main() {
    let args = Args::parse();

    let lexicon = if let Some(path) = args.lexicon {
        let raw = std::fs::read_to_string(path).expect("Failed to read lexicon");
        Lexicon::load(&raw).expect("Invalid lexicon TOML")
    } else {
        Lexicon::default()
    };

    let scorer = Scorer::new(&lexicon);
    let llm_bridge = LlmBridge::new(
        args.cache_dir,
        args.llm_endpoint,
        args.llm_key,
        args.llm_model,
    );

    let sentences = Segmenter::sentences(&args.text);
    let mut claims: Vec<Claim> = Vec::new();
    let mut graph = KnowledgeGraph::new();

    #[cfg(feature = "llm")]
    let rt = tokio::runtime::Runtime::new().unwrap();

    for (i, sentence) in sentences.iter().enumerate() {
        let tokens = Segmenter::tokens(sentence);
        let token_scores = scorer.score_tokens(&tokens);

        // Optional LLM enrichment (claim-level only, never contaminates per-token scores)
        let mut llm_fact_score: Option<f32> = None;
        if args.llm {
            let req = LlmRequest {
                claim: sentence.clone(),
                context: args.text.clone(),
                ask: "fact_check".to_string(),
            };

            #[cfg(feature = "llm")]
            {
                if let Some(resp) = rt.block_on(llm_bridge.query(&req)) {
                    llm_fact_score = Some(resp.score);
                }
            }
            #[cfg(not(feature = "llm"))]
            {
                if let Some(resp) = llm_bridge.query(&req) {
                    llm_fact_score = Some(resp.score);
                }
            }
        }

        let claim = Claim {
            id: i,
            text: sentence.clone(),
            tokens: token_scores,
            truth_value: None,
            llm_fact_score,
        };

        graph.auto_link_claim(sentence, i);
        claims.push(claim);
    }

    let conflicts = ConflictDetector::detect(&claims);
    let analysis = Solver::solve(claims, &conflicts);

    // Add graph cycle warnings
    let cycles = graph.detect_cycles();
    if !cycles.is_empty() {
        println!(
            "WARNING: {} cyclic dependency(ies) detected in knowledge graph.",
            cycles.len()
        );
    }

    if args.json {
        print_json(&analysis);
    } else {
        print_report(&analysis);
    }
}
