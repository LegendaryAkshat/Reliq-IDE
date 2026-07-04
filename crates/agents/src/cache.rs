use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[async_trait::async_trait]
pub trait PromptCache: Send + Sync {
    async fn get(&self, key: &str) -> Option<Value>;
    async fn set(&self, key: &str, value: &Value);
}

#[async_trait::async_trait]
pub trait CompletionCache: Send + Sync {
    async fn get(&self, key: &str) -> Option<Value>;
    async fn set(&self, key: &str, value: &Value);
}

#[async_trait::async_trait]
pub trait ArtifactCache: Send + Sync {
    async fn get(&self, key: &str) -> Option<Value>;
    async fn set(&self, key: &str, value: &Value);
}

/// A cache implementation that does nothing.
#[derive(Default)]
pub struct NoOpCache;

#[async_trait::async_trait]
impl PromptCache for NoOpCache {
    async fn get(&self, _key: &str) -> Option<Value> {
        None
    }
    async fn set(&self, _key: &str, _value: &Value) {}
}

#[async_trait::async_trait]
impl CompletionCache for NoOpCache {
    async fn get(&self, _key: &str) -> Option<Value> {
        None
    }
    async fn set(&self, _key: &str, _value: &Value) {}
}

#[async_trait::async_trait]
impl ArtifactCache for NoOpCache {
    async fn get(&self, _key: &str) -> Option<Value> {
        None
    }
    async fn set(&self, _key: &str, _value: &Value) {}
}

/// A thread-safe, in-memory cache implementation.
#[derive(Default)]
pub struct MemoryCache {
    store: Arc<Mutex<HashMap<String, Value>>>,
}

impl MemoryCache {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl PromptCache for MemoryCache {
    async fn get(&self, key: &str) -> Option<Value> {
        let store = self.store.lock().unwrap();
        store.get(key).cloned()
    }
    async fn set(&self, key: &str, value: &Value) {
        let mut store = self.store.lock().unwrap();
        store.insert(key.to_string(), value.clone());
    }
}

#[async_trait::async_trait]
impl CompletionCache for MemoryCache {
    async fn get(&self, key: &str) -> Option<Value> {
        let store = self.store.lock().unwrap();
        store.get(key).cloned()
    }
    async fn set(&self, key: &str, value: &Value) {
        let mut store = self.store.lock().unwrap();
        store.insert(key.to_string(), value.clone());
    }
}

#[async_trait::async_trait]
impl ArtifactCache for MemoryCache {
    async fn get(&self, key: &str) -> Option<Value> {
        let store = self.store.lock().unwrap();
        store.get(key).cloned()
    }
    async fn set(&self, key: &str, value: &Value) {
        let mut store = self.store.lock().unwrap();
        store.insert(key.to_string(), value.clone());
    }
}
