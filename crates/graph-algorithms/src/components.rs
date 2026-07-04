use std::collections::{HashSet, HashMap};
use reliq_knowledge_graph::{GraphStore, NodeId};

pub struct TarjanScc<'a> {
    store: &'a dyn GraphStore,
    index: usize,
    indices: HashMap<NodeId, usize>,
    lowlinks: HashMap<NodeId, usize>,
    on_stack: HashSet<NodeId>,
    stack: Vec<NodeId>,
    sccs: Vec<Vec<NodeId>>,
}

impl<'a> TarjanScc<'a> {
    pub fn new(store: &'a dyn GraphStore) -> Self {
        Self {
            store,
            index: 0,
            indices: HashMap::new(),
            lowlinks: HashMap::new(),
            on_stack: HashSet::new(),
            stack: Vec::new(),
            sccs: Vec::new(),
        }
    }

    pub fn run(mut self) -> anyhow::Result<Vec<Vec<NodeId>>> {
        let nodes = self.store.get_all_nodes()?;
        for node in &nodes {
            if !self.indices.contains_key(&node.id) {
                self.strongconnect(&node.id)?;
            }
        }
        Ok(self.sccs)
    }

    fn strongconnect(&mut self, u: &NodeId) -> anyhow::Result<()> {
        self.indices.insert(u.clone(), self.index);
        self.lowlinks.insert(u.clone(), self.index);
        self.index += 1;
        self.stack.push(u.clone());
        self.on_stack.insert(u.clone());

        let neighbors = self.store.get_neighbors(u)?;
        for (_, node) in neighbors {
            let v = node.id;
            if !self.indices.contains_key(&v) {
                self.strongconnect(&v)?;
                let u_low = self.lowlinks[u];
                let v_low = self.lowlinks[&v];
                self.lowlinks.insert(u.clone(), u_low.min(v_low));
            } else if self.on_stack.contains(&v) {
                let u_low = self.lowlinks[u];
                let v_index = self.indices[&v];
                self.lowlinks.insert(u.clone(), u_low.min(v_index));
            }
        }

        if self.lowlinks[u] == self.indices[u] {
            let mut scc = Vec::new();
            while let Some(w) = self.stack.pop() {
                self.on_stack.remove(&w);
                scc.push(w.clone());
                if &w == u {
                    break;
                }
            }
            self.sccs.push(scc);
        }

        Ok(())
    }
}

/// Compute all strongly connected components in the graph
pub fn find_sccs(store: &dyn GraphStore) -> anyhow::Result<Vec<Vec<NodeId>>> {
    TarjanScc::new(store).run()
}
