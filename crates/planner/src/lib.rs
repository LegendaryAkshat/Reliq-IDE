#![forbid(unsafe_code)]
#![deny(missing_docs, rust_2018_idioms, unused_must_use)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::self_only_used_in_recursion)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::needless_pass_by_value)]

//! The planning engine for Reliq.
//!
//! This crate is strictly deterministic and provides the foundation for task decomposition,
//! scheduling, and immutable pipeline execution.

/// Decomposer module.
pub mod decomposer;
/// Diagnostics module.
pub mod diagnostics;
/// Execution fingerprint module.
pub mod fingerprint;
/// Graph module.
pub mod graph;
/// Hash module.
pub mod hash;
/// Pipeline module.
pub mod pipeline;
/// Execution plan module.
pub mod plan;
/// Registry module.
pub mod registry;
/// Reuse planning pass.
pub mod reuse_planner;
/// Task and Capability module.
pub mod task;
/// Reuse resolution traits.
pub mod traits;

#[cfg(test)]
mod tests {

    use crate::decomposer::{ComponentVersion, DecomposerId, ObjectiveDecomposer};
    use crate::graph::{DependencyGraph, NodeId};
    use crate::hash::PlanHash;
    use crate::pipeline::PlanningPipeline;
    use crate::registry::RegistryBuilder;
    use proptest::prelude::*;
    use std::sync::Arc;

    #[derive(Debug)]
    struct MockDecomposer {
        id: String,
        data: Vec<u8>,
    }

    impl ObjectiveDecomposer for MockDecomposer {
        fn id(&self) -> DecomposerId {
            DecomposerId(self.id.clone())
        }

        fn version(&self) -> ComponentVersion {
            ComponentVersion("1.0.0".to_string())
        }

        fn decompose(&self) -> Result<(), anyhow::Error> {
            Ok(())
        }

        fn canonical_bytes(&self) -> Vec<u8> {
            let mut bytes = self.id.as_bytes().to_vec();
            bytes.extend_from_slice(&self.data);
            bytes
        }
    }

    #[test]
    fn test_registry_freeze_immutability() {
        let builder = RegistryBuilder::new().register(Arc::new(MockDecomposer {
            id: "A".to_string(),
            data: vec![1],
        }));

        let frozen = builder.freeze();

        let pipeline = PlanningPipeline::new(frozen);
        assert_eq!(pipeline.active_decomposers().len(), 1);
        assert_eq!(pipeline.active_decomposers()[0].id.0, "A");
    }

    #[test]
    fn test_canonical_serialization_bytes_to_hash() {
        let obj1 = MockDecomposer {
            id: "test".to_string(),
            data: vec![42, 43],
        };
        let obj2 = MockDecomposer {
            id: "test".to_string(),
            data: vec![42, 43],
        };

        let hash1 = PlanHash::compute(&obj1 as &dyn ObjectiveDecomposer);
        let hash2 = PlanHash::compute(&obj2 as &dyn ObjectiveDecomposer);

        assert_eq!(hash1, hash2);

        let obj3 = MockDecomposer {
            id: "test".to_string(),
            data: vec![42, 44],
        };
        let hash3 = PlanHash::compute(&obj3 as &dyn ObjectiveDecomposer);
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_canonical_serialization_roundtrip() {
        let obj = MockDecomposer {
            id: "roundtrip".to_string(),
            data: vec![1, 2, 3],
        };
        let hash = PlanHash::compute(&obj as &dyn ObjectiveDecomposer);

        // Serialize
        let json = serde_json::to_string(&hash).unwrap();
        // Deserialize
        let deserialized_hash: PlanHash = serde_json::from_str(&json).unwrap();

        assert_eq!(hash, deserialized_hash);
    }

    #[test]
    fn test_deterministic_ordering_from_registry() {
        let dec_a = Arc::new(MockDecomposer {
            id: "A".to_string(),
            data: vec![],
        });
        let dec_b = Arc::new(MockDecomposer {
            id: "B".to_string(),
            data: vec![],
        });
        let dec_c = Arc::new(MockDecomposer {
            id: "C".to_string(),
            data: vec![],
        });

        let builder = RegistryBuilder::new()
            .register(dec_c.clone())
            .register(dec_a.clone())
            .register(dec_b.clone());

        let frozen = builder.freeze();
        let pipeline = PlanningPipeline::new(frozen);

        let active = pipeline.active_decomposers();
        assert_eq!(active.len(), 3);
        assert_eq!(active[0].id.0, "A");
        assert_eq!(active[1].id.0, "B");
        assert_eq!(active[2].id.0, "C");
    }

    #[test]
    fn test_duplicate_registry_insert_overwrites() {
        let dec_a1 = Arc::new(MockDecomposer {
            id: "A".to_string(),
            data: vec![1],
        });
        let dec_a2 = Arc::new(MockDecomposer {
            id: "A".to_string(),
            data: vec![2],
        });

        let builder = RegistryBuilder::new().register(dec_a1).register(dec_a2);

        let frozen = builder.freeze();
        let decomp = frozen.get(&DecomposerId("A".to_string())).unwrap();
        assert_eq!(decomp.canonical_bytes(), vec![65, 2]); // 'A' in ascii is 65
    }

    #[test]
    fn test_graph_validation_detects_self_loop() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("A"));
        graph.edges.push((NodeId::from("A"), NodeId::from("A")));

        let res = graph.validate();
        assert!(matches!(
            res,
            Err(crate::diagnostics::PlannerDiagnosticCode::SelfLoop(_))
        ));
    }

    #[test]
    fn test_graph_validation_detects_duplicate_edge() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("A"));
        graph.nodes.insert(NodeId::from("B"));
        graph.edges.push((NodeId::from("A"), NodeId::from("B")));
        graph.edges.push((NodeId::from("A"), NodeId::from("B")));

        let res = graph.validate();
        assert!(matches!(
            res,
            Err(crate::diagnostics::PlannerDiagnosticCode::DuplicateEdge { .. })
        ));
    }

    #[test]
    fn test_graph_validation_detects_unknown_reference() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("A"));
        graph.edges.push((NodeId::from("A"), NodeId::from("B")));

        let res = graph.validate();
        assert!(matches!(
            res,
            Err(crate::diagnostics::PlannerDiagnosticCode::UnknownTaskReference(_))
        ));
    }

    #[test]
    fn test_graph_validation_detects_cycle() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("A"));
        graph.nodes.insert(NodeId::from("B"));
        graph.nodes.insert(NodeId::from("C"));

        graph.edges.push((NodeId::from("A"), NodeId::from("B")));
        graph.edges.push((NodeId::from("B"), NodeId::from("C")));
        graph.edges.push((NodeId::from("C"), NodeId::from("A")));

        let res = graph.validate();
        assert!(matches!(
            res,
            Err(crate::diagnostics::PlannerDiagnosticCode::CycleDetected)
        ));
    }

    #[test]
    fn test_graph_validation_idempotency() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("A"));
        graph.nodes.insert(NodeId::from("B"));
        graph.edges.push((NodeId::from("A"), NodeId::from("B")));

        assert!(graph.validate().is_ok());
        // Verify graph was not mutated or state ruined
        assert!(graph.validate().is_ok());
    }

    #[test]
    fn test_deterministic_scheduler_diamond() {
        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("Root"));
        graph.nodes.insert(NodeId::from("Mid1"));
        graph.nodes.insert(NodeId::from("Mid2"));
        graph.nodes.insert(NodeId::from("Leaf"));

        graph
            .edges
            .push((NodeId::from("Root"), NodeId::from("Mid2")));
        graph
            .edges
            .push((NodeId::from("Root"), NodeId::from("Mid1")));
        graph
            .edges
            .push((NodeId::from("Mid1"), NodeId::from("Leaf")));
        graph
            .edges
            .push((NodeId::from("Mid2"), NodeId::from("Leaf")));

        let order1 = graph.topological_sort().unwrap();

        // Let's re-insert edges in different order, nodes are hashset so inherently unordered insertion
        let mut graph2 = DependencyGraph::new();
        graph2.nodes.insert(NodeId::from("Root"));
        graph2.nodes.insert(NodeId::from("Mid1"));
        graph2.nodes.insert(NodeId::from("Mid2"));
        graph2.nodes.insert(NodeId::from("Leaf"));

        graph2
            .edges
            .push((NodeId::from("Mid2"), NodeId::from("Leaf")));
        graph2
            .edges
            .push((NodeId::from("Root"), NodeId::from("Mid1")));
        graph2
            .edges
            .push((NodeId::from("Mid1"), NodeId::from("Leaf")));
        graph2
            .edges
            .push((NodeId::from("Root"), NodeId::from("Mid2")));

        let order2 = graph2.topological_sort().unwrap();

        assert_eq!(
            order1, order2,
            "Scheduler output must be purely deterministic"
        );
    }

    proptest! {
        #[test]
        fn prop_serialize_deserialize_idempotent(bytes in prop::collection::vec(any::<u8>(), 0..100)) {
            let obj = MockDecomposer { id: "prop".to_string(), data: bytes };
            let hash = PlanHash::compute(&obj as &dyn ObjectiveDecomposer);

            let json = serde_json::to_string(&hash).unwrap();
            let deserialized_hash: PlanHash = serde_json::from_str(&json).unwrap();

            prop_assert_eq!(hash, deserialized_hash);
        }

        #[test]
        fn prop_graph_scheduler_rejects_cycles(cycles in 1usize..10) {
            let mut graph = DependencyGraph::new();
            for i in 0..cycles {
                let n1 = NodeId::from(format!("A{i}").as_str());
                let n2 = NodeId::from(format!("B{i}").as_str());
                graph.nodes.insert(n1.clone());
                graph.nodes.insert(n2.clone());
                graph.edges.push((n1.clone(), n2.clone()));
                graph.edges.push((n2.clone(), n1.clone()));
            }

            prop_assert!(graph.validate().is_err());
            prop_assert!(graph.topological_sort().is_err());
        }
    }
}
