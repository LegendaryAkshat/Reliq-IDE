use chrono::Utc;
use std::sync::Arc;

use crate::cache::{ContextCache, FusionCache, RetrievalCache};
use crate::context::RetrievalContext;
use crate::context_builder::ContextBuilder;
use crate::ids::{PipelineVersion, RetrieverId, SchemaVersion};
use crate::manifest::{ExecutionStep, ExecutionTrace, RetrievalManifest};
use crate::metrics::{OrchestrationMetrics, RetrievalStage, StageTiming};
use crate::planner::RetrievalPlanner;
use crate::query::RetrievalQuery;
use crate::ranking::RetrievalRanker;
use crate::registry::{FilterRegistry, FusionRegistry, RetrieverRegistry};
use reliq_knowledge_graph::store::GraphStore;

pub struct RetrievalOrchestrator {
    retriever_registry: RetrieverRegistry,
    filter_registry: FilterRegistry,
    fusion_registry: FusionRegistry,
    planner: RetrievalPlanner,
    context_builder: ContextBuilder,
    context_cache: ContextCache,
    retrieval_cache: RetrievalCache,
    fusion_cache: FusionCache,
}

impl RetrievalOrchestrator {
    pub fn new(
        store: Arc<dyn GraphStore>,
        retriever_registry: RetrieverRegistry,
        filter_registry: FilterRegistry,
        fusion_registry: FusionRegistry,
        pipeline_version: PipelineVersion,
    ) -> Self {
        Self {
            retriever_registry,
            filter_registry,
            fusion_registry,
            planner: RetrievalPlanner::new(pipeline_version),
            context_builder: ContextBuilder::new(store),
            context_cache: ContextCache::new(),
            retrieval_cache: RetrievalCache::new(),
            fusion_cache: FusionCache::new(),
        }
    }

    pub async fn execute(&self, query: RetrievalQuery) -> anyhow::Result<RetrievalContext> {
        let total_start = Utc::now();
        let mut stages = Vec::new();
        let mut steps = Vec::new();
        let mut cache_lookup_count = 0;

        cache_lookup_count += 1;
        if let Some(cached_ctx) = self.context_cache.get(&query) {
            let mut cached_ctx = cached_ctx;
            cached_ctx.manifest.execution_metrics.cache_lookup_count = cache_lookup_count;
            return Ok(cached_ctx);
        }

        let plan_start = Utc::now();
        let plan = self.planner.plan(query.clone());
        let plan_duration = Utc::now()
            .signed_duration_since(plan_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::Planning,
            duration_ms: plan_duration,
        });
        steps.push(ExecutionStep {
            stage: RetrievalStage::Planning,
            component: "RetrievalPlanner".to_string(),
            started_at: plan_start,
            duration_ms: plan_duration,
            result_count: 1,
        });

        let retrieval_start = Utc::now();
        let mut raw_results = Vec::new();
        let mut retrievers_executed = Vec::new();

        cache_lookup_count += 1;
        if let Some(cached_retrieval) = self.retrieval_cache.get(&query) {
            raw_results = cached_retrieval;
            retrievers_executed = raw_results.iter().map(|r| r.retriever.clone()).collect();
        } else {
            for &cap in &plan.required_capabilities {
                let active_retrievers = self.retriever_registry.get_retrievers_by_capability(cap);
                for retriever in active_retrievers {
                    let step_start = Utc::now();
                    let res = retriever.retrieve(&query).await?;
                    let step_duration = Utc::now()
                        .signed_duration_since(step_start)
                        .num_milliseconds() as u64;
                    let count = res.len();

                    raw_results.extend(res);
                    retrievers_executed.push(RetrieverId::new(retriever.name()));

                    steps.push(ExecutionStep {
                        stage: RetrievalStage::Retrieval,
                        component: retriever.name().to_string(),
                        started_at: step_start,
                        duration_ms: step_duration,
                        result_count: count,
                    });
                }
            }
            self.retrieval_cache.insert(&query, raw_results.clone());
        }

        let retrieval_duration = Utc::now()
            .signed_duration_since(retrieval_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::Retrieval,
            duration_ms: retrieval_duration,
        });

        let fusion_start = Utc::now();
        let fusion_strategy = self
            .fusion_registry
            .get(&plan.fusion_strategy)
            .ok_or_else(|| {
                anyhow::anyhow!("Fusion strategy '{}' not registered", plan.fusion_strategy)
            })?;

        cache_lookup_count += 1;
        let fused_results = if let Some(cached_fusion) = self.fusion_cache.get(&plan) {
            cached_fusion
        } else {
            let res = fusion_strategy.fuse(&raw_results);
            self.fusion_cache.insert(&plan, res.clone());
            res
        };

        let fusion_duration = Utc::now()
            .signed_duration_since(fusion_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::Fusion,
            duration_ms: fusion_duration,
        });
        steps.push(ExecutionStep {
            stage: RetrievalStage::Fusion,
            component: fusion_strategy.name().to_string(),
            started_at: fusion_start,
            duration_ms: fusion_duration,
            result_count: fused_results.len(),
        });

        let filter_start = Utc::now();
        let mut filtered_results = fused_results;
        let mut filters_applied = Vec::new();

        for &filter_kind in &plan.required_filters {
            if let Some(filter) = self.filter_registry.get_filter_by_kind(filter_kind) {
                let step_start = Utc::now();
                filtered_results = filter.apply(filtered_results);
                let step_duration = Utc::now()
                    .signed_duration_since(step_start)
                    .num_milliseconds() as u64;
                filters_applied.push(filter_kind);

                steps.push(ExecutionStep {
                    stage: RetrievalStage::Filtering,
                    component: filter.name().to_string(),
                    started_at: step_start,
                    duration_ms: step_duration,
                    result_count: filtered_results.len(),
                });
            }
        }

        let filter_duration = Utc::now()
            .signed_duration_since(filter_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::Filtering,
            duration_ms: filter_duration,
        });

        let ranking_start = Utc::now();
        let ranked_results = RetrievalRanker::rank(filtered_results, &plan.ranking_policy);
        let ranking_duration = Utc::now()
            .signed_duration_since(ranking_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::Ranking,
            duration_ms: ranking_duration,
        });
        steps.push(ExecutionStep {
            stage: RetrievalStage::Ranking,
            component: "RetrievalRanker".to_string(),
            started_at: ranking_start,
            duration_ms: ranking_duration,
            result_count: ranked_results.len(),
        });

        let builder_start = Utc::now();
        let total_latency = Utc::now()
            .signed_duration_since(total_start)
            .num_milliseconds() as u64;

        let orchestration_metrics = OrchestrationMetrics {
            stages: stages.clone(),
            cache_lookup_count,
            parallel_tasks: plan.required_capabilities.len(),
            total_latency_ms: total_latency,
        };

        let manifest = RetrievalManifest {
            plan: plan.clone(),
            retrievers_executed,
            fusion_strategy: plan.fusion_strategy.clone(),
            filters_applied,
            execution_metrics: orchestration_metrics,
            execution_trace: ExecutionTrace {
                steps: steps.clone(),
            },
            pipeline_version: plan.pipeline_version.clone(),
            schema_version: SchemaVersion::new("1.0.0"),
            generated_at: Utc::now(),
        };

        let mut context = self
            .context_builder
            .build(&query, manifest, ranked_results, &raw_results)
            .await?;
        let builder_duration = Utc::now()
            .signed_duration_since(builder_start)
            .num_milliseconds() as u64;
        stages.push(StageTiming {
            stage: RetrievalStage::ContextBuilding,
            duration_ms: builder_duration,
        });

        let final_latency = Utc::now()
            .signed_duration_since(total_start)
            .num_milliseconds() as u64;
        context.manifest.execution_metrics.stages = stages;
        context.manifest.execution_metrics.total_latency_ms = final_latency;

        self.context_cache.insert(&query, context.clone());

        Ok(context)
    }
}
