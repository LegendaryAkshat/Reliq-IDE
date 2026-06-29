use crate::models::ProgramNode;

#[derive(Debug, Clone, Default)]
pub struct DataLineageGraph {
    pub edges: Vec<LineageEdge>,
}

#[derive(Debug, Clone)]
pub struct LineageEdge {
    pub source: String,
    pub target: String,
    pub operation: String,
    pub paragraph: Option<String>,
    pub expression: Option<String>,
}

pub fn build_data_lineage(program: &ProgramNode) -> DataLineageGraph {
    let mut dlg = DataLineageGraph::default();

    for para in &program.paragraphs {
        let pname = para.name.clone();

        for mv in &para.moves {
            for src in &mv.sources {
                for tgt in &mv.targets {
                    dlg.edges.push(LineageEdge {
                        source: src.to_uppercase(),
                        target: tgt.to_uppercase(),
                        operation: "MOVE".to_string(),
                        paragraph: Some(pname.clone()),
                        expression: None,
                    });
                }
            }
        }

        for cp in &para.computes {
            if cp.operands.is_empty() {
                dlg.edges.push(LineageEdge {
                    source: cp.expression.chars().take(60).collect(),
                    target: cp.target.to_uppercase(),
                    operation: "COMPUTE".to_string(),
                    paragraph: Some(pname.clone()),
                    expression: Some(cp.expression.clone()),
                });
            } else {
                for op in &cp.operands {
                    dlg.edges.push(LineageEdge {
                        source: op.to_uppercase(),
                        target: cp.target.to_uppercase(),
                        operation: "COMPUTE".to_string(),
                        paragraph: Some(pname.clone()),
                        expression: Some(cp.expression.clone()),
                    });
                }
            }
        }

        for arith in &para.arithmetic {
            for op in &arith.operands {
                for tgt in &arith.targets {
                    dlg.edges.push(LineageEdge {
                        source: op.to_uppercase(),
                        target: tgt.to_uppercase(),
                        operation: arith.operation.clone(),
                        paragraph: Some(pname.clone()),
                        expression: None,
                    });
                }
            }
        }
    }

    dlg
}
