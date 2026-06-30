//! Deterministic HTML step summary from the static JCL parser (no LLM).

use reliq_jcl_engine::models::output::AnalysisResult;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn build_graph_summary(result: &AnalysisResult) -> String {
    let summary = match result.summaries.first() {
        Some(s) => s,
        None => {
            return "<p class='summary-empty'>No analysis summary available.</p>".to_string();
        }
    };

    let mut parts = vec![
        "<div class='graph-summary'>".to_string(),
        format!(
            "<p class='summary-lead'>Job <strong>{}</strong> — {} step(s). \
             Built by the static JCL engine (no AI / no LLM).</p>",
            html_escape(&summary.job),
            summary.steps.len()
        ),
        "<section class='summary-phase'><h4>Step summary</h4><ul>".to_string(),
    ];

    for ss in &summary.steps {
        let mut line = format!("<li><strong>{}</strong>", html_escape(&ss.step));

        let mut chain: Vec<String> = Vec::new();
        if let Some(ref proc) = ss.proc {
            chain.push(format!("PROC {proc}"));
        }
        if let Some(ref utility) = ss.utility {
            chain.push(utility.clone());
        } else if let Some(ref launcher) = ss.launcher {
            chain.push(launcher.clone());
        }
        if let Some(ref program) = ss.program {
            let launcher = ss.launcher.as_deref().unwrap_or("");
            if program != launcher {
                chain.push(program.clone());
            }
        }
        if !chain.is_empty() {
            line.push_str(" — ");
            line.push_str(&html_escape(&chain.join(" → ")));
        }

        let mut tags: Vec<String> = Vec::new();
        if let Some(ref psb) = ss.psb {
            tags.push(format!("PSB {psb}"));
        }
        if let Some(ref plan) = ss.db2_plan {
            tags.push(format!("PLAN {plan}"));
        }
        if !tags.is_empty() {
            line.push_str(&format!(
                " <span class='summary-cond'>({})</span>",
                html_escape(&tags.join(", "))
            ));
        }

        if !ss.consumes.is_empty() {
            let shown: Vec<_> = ss.consumes.iter().take(4).cloned().collect();
            let mut reads = html_escape(&shown.join(", "));
            if ss.consumes.len() > 4 {
                reads.push_str(&format!(" +{} more", ss.consumes.len() - 4));
            }
            line.push_str(&format!(
                "<br><span class='summary-cond'>reads: {reads}</span>"
            ));
        }
        if !ss.produces.is_empty() {
            let shown: Vec<_> = ss.produces.iter().take(4).cloned().collect();
            let mut writes = html_escape(&shown.join(", "));
            if ss.produces.len() > 4 {
                writes.push_str(&format!(" +{} more", ss.produces.len() - 4));
            }
            line.push_str(&format!(
                "<br><span class='summary-cond'>writes: {writes}</span>"
            ));
        }

        line.push_str("</li>");
        parts.push(line);
    }

    parts.push("</ul></section>".to_string());
    parts.push("</div>".to_string());
    parts.join("")
}
