use std::collections::HashMap;
use std::sync::RwLock;

use crate::context::RetrievalContext;
use crate::fusion::FusedResult;
use crate::plan::RetrievalPlan;
use crate::query::RetrievalQuery;
use crate::retriever::RetrievalResult;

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
    pub fn get(&self, query: &RetrievalQuery) -> Option<String> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &RetrievalQuery, val: String) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct RetrievalCache {
    cache: RwLock<HashMap<String, Vec<RetrievalResult>>>,
}

impl Default for RetrievalCache {
    fn default() -> Self {
        Self::new()
    }
}

impl RetrievalCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &RetrievalQuery) -> Option<Vec<RetrievalResult>> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &RetrievalQuery, val: Vec<RetrievalResult>) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct FusionCache {
    cache: RwLock<HashMap<String, Vec<FusedResult>>>,
}

impl Default for FusionCache {
    fn default() -> Self {
        Self::new()
    }
}

impl FusionCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, plan: &RetrievalPlan) -> Option<Vec<FusedResult>> {
        let key = serde_json::to_string(plan).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, plan: &RetrievalPlan, val: Vec<FusedResult>) {
        if let Ok(key) = serde_json::to_string(plan) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}

pub struct ContextCache {
    cache: RwLock<HashMap<String, RetrievalContext>>,
}

impl Default for ContextCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn get(&self, query: &RetrievalQuery) -> Option<RetrievalContext> {
        let key = serde_json::to_string(query).ok()?;
        self.cache.read().unwrap().get(&key).cloned()
    }
    pub fn insert(&self, query: &RetrievalQuery, val: RetrievalContext) {
        if let Ok(key) = serde_json::to_string(query) {
            self.cache.write().unwrap().insert(key, val);
        }
    }
}
