use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Entity(String),
    Claim(String),
    Action(String),
    Value(String),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum EdgeKind {
    Supports,
    Contradicts,
    Entails,
    Causes,
    Harms,
    Benefits,
}

pub struct KnowledgeGraph {
    pub graph: DiGraph<NodeKind, EdgeKind>,
    pub index_map: HashMap<String, NodeIndex>,
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            index_map: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, kind: NodeKind) -> NodeIndex {
        let key = Self::node_key(&kind);
        if let Some(&idx) = self.index_map.get(&key) {
            return idx;
        }
        let idx = self.graph.add_node(kind);
        self.index_map.insert(key, idx);
        idx
    }

    pub fn add_edge(&mut self, from: NodeIndex, to: NodeIndex, kind: EdgeKind) {
        self.graph.add_edge(from, to, kind);
    }

    pub fn node_key(kind: &NodeKind) -> String {
        match kind {
            NodeKind::Entity(s) => format!("entity:{}", s),
            NodeKind::Claim(s) => format!("claim:{}", s),
            NodeKind::Action(s) => format!("action:{}", s),
            NodeKind::Value(s) => format!("value:{}", s),
        }
    }

    pub fn auto_link_claim(&mut self, claim_text: &str, claim_id: usize) {
        let claim_node = self.add_node(NodeKind::Claim(format!("{}: {}", claim_id, claim_text)));

        // Simple entity extraction: capitalized words, acronyms, or quoted phrases
        let re =
            regex::Regex::new(r#"[A-Z][a-z]+(?:\s+[A-Z][a-z]+)*|[A-Z]{2,}|\"([^\"]+)\""#).unwrap();
        for mat in re.find_iter(claim_text) {
            let entity_name = mat.as_str().trim_matches('"').to_string();
            let entity_node = self.add_node(NodeKind::Entity(entity_name));
            self.add_edge(entity_node, claim_node, EdgeKind::Supports);
        }

        let lower = claim_text.to_lowercase();

        // Action detection
        let actions = [
            "kill", "steal", "help", "save", "build", "destroy", "create", "remove",
        ];
        for action in &actions {
            if lower.contains(action) {
                let action_node = self.add_node(NodeKind::Action(action.to_string()));
                self.add_edge(action_node, claim_node, EdgeKind::Causes);
            }
        }

        // Value detection
        let values = ["truth", "fairness", "justice", "harm", "safety", "freedom"];
        for value in &values {
            if lower.contains(value) {
                let value_node = self.add_node(NodeKind::Value(value.to_string()));
                self.add_edge(value_node, claim_node, EdgeKind::Supports);
            }
        }

        // Negation / contradiction edges between claims are handled by conflict detector
    }

    pub fn detect_cycles(&self) -> Vec<Vec<NodeIndex>> {
        let sccs = petgraph::algo::tarjan_scc(&self.graph);
        sccs.into_iter().filter(|c| c.len() > 1).collect()
    }
}

impl Default for KnowledgeGraph {
    fn default() -> Self {
        Self::new()
    }
}
