use std::collections::HashMap;
use std::sync::Arc;

pub trait Registry<T: ?Sized>: Send + Sync {
    fn register(&mut self, id: String, item: Arc<T>);
    fn unregister(&mut self, id: &str);
    fn contains(&self, id: &str) -> bool;
    fn get(&self, id: &str) -> Option<Arc<T>>;
    fn list(&self) -> Vec<(String, Arc<T>)>;
}

pub struct RegistryContainer<T: ?Sized> {
    items: HashMap<String, Arc<T>>,
}

impl<T: ?Sized> Default for RegistryContainer<T> {
    fn default() -> Self {
        Self {
            items: HashMap::new(),
        }
    }
}

impl<T: ?Sized + Send + Sync> Registry<T> for RegistryContainer<T> {
    fn register(&mut self, id: String, item: Arc<T>) {
        self.items.insert(id, item);
    }

    fn unregister(&mut self, id: &str) {
        self.items.remove(id);
    }

    fn contains(&self, id: &str) -> bool {
        self.items.contains_key(id)
    }

    fn get(&self, id: &str) -> Option<Arc<T>> {
        self.items.get(id).cloned()
    }

    fn list(&self) -> Vec<(String, Arc<T>)> {
        self.items
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

use crate::filters::RetrievalFilter;
use crate::fusion::FusionStrategy;
use crate::ids::{FilterId, FusionId, RetrieverId};
use crate::retriever::{RetrievalCapability, Retriever};

#[derive(Default)]
pub struct RetrieverRegistry {
    inner: RegistryContainer<dyn Retriever>,
}

impl RetrieverRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: RetrieverId, retriever: Arc<dyn Retriever>) {
        self.inner.register(id.0, retriever);
    }

    pub fn unregister(&mut self, id: &RetrieverId) {
        self.inner.unregister(&id.0);
    }

    pub fn contains(&self, id: &RetrieverId) -> bool {
        self.inner.contains(&id.0)
    }

    pub fn get(&self, id: &RetrieverId) -> Option<Arc<dyn Retriever>> {
        self.inner.get(&id.0)
    }

    pub fn get_retrievers_by_capability(
        &self,
        capability: RetrievalCapability,
    ) -> Vec<Arc<dyn Retriever>> {
        self.inner
            .list()
            .into_iter()
            .filter(|(_, r)| r.capability() == capability)
            .map(|(_, r)| r)
            .collect()
    }
}

#[derive(Default)]
pub struct FilterRegistry {
    inner: RegistryContainer<dyn RetrievalFilter>,
}

impl FilterRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: FilterId, filter: Arc<dyn RetrievalFilter>) {
        self.inner.register(id.0, filter);
    }

    pub fn unregister(&mut self, id: &FilterId) {
        self.inner.unregister(&id.0);
    }

    pub fn contains(&self, id: &FilterId) -> bool {
        self.inner.contains(&id.0)
    }

    pub fn get(&self, id: &FilterId) -> Option<Arc<dyn RetrievalFilter>> {
        self.inner.get(&id.0)
    }

    pub fn get_filter_by_kind(
        &self,
        kind: crate::plan::RetrievalFilterKind,
    ) -> Option<Arc<dyn RetrievalFilter>> {
        self.inner
            .list()
            .into_iter()
            .find(|(_, f)| f.filter_kind() == kind)
            .map(|(_, f)| f)
    }
}

#[derive(Default)]
pub struct FusionRegistry {
    inner: RegistryContainer<dyn FusionStrategy>,
}

impl FusionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: FusionId, fusion: Arc<dyn FusionStrategy>) {
        self.inner.register(id.0, fusion);
    }

    pub fn unregister(&mut self, id: &FusionId) {
        self.inner.unregister(&id.0);
    }

    pub fn contains(&self, id: &FusionId) -> bool {
        self.inner.contains(&id.0)
    }

    pub fn get(&self, id: &FusionId) -> Option<Arc<dyn FusionStrategy>> {
        self.inner.get(&id.0)
    }
}
