use crate::bundle::EvidenceBundle;
use crate::provider::CandidateEvidence;
use crate::query::EvidenceQuery;
use crate::ranking::RankedEvidence;
use std::collections::HashMap;
use std::sync::RwLock;

pub struct QueryCache {
    cache: RwLock<HashMap<String, String>>,
}

impl Default for QueryCache {
    fn default() -> Self {
        Self::new()
    }
}

impl QueryCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &EvidenceQuery) -> Option<String> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &EvidenceQuery, val: String) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct EvidenceCache {
    cache: RwLock<HashMap<String, Vec<CandidateEvidence>>>,
}

impl Default for EvidenceCache {
    fn default() -> Self {
        Self::new()
    }
}

impl EvidenceCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &EvidenceQuery) -> Option<Vec<CandidateEvidence>> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &EvidenceQuery, val: Vec<CandidateEvidence>) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct BundleCache {
    cache: RwLock<HashMap<String, EvidenceBundle>>,
}

impl Default for BundleCache {
    fn default() -> Self {
        Self::new()
    }
}

impl BundleCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &EvidenceQuery) -> Option<EvidenceBundle> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &EvidenceQuery, val: EvidenceBundle) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct RankingCache {
    cache: RwLock<HashMap<String, Vec<RankedEvidence>>>,
}

impl Default for RankingCache {
    fn default() -> Self {
        Self::new()
    }
}

impl RankingCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &EvidenceQuery) -> Option<Vec<RankedEvidence>> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &EvidenceQuery, val: Vec<RankedEvidence>) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}
