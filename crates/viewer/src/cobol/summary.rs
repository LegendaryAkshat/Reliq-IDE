//! COBOL viewer summary HTML.

use reliq_cobol_engine::output::AnalysisResult;

pub fn build_graph_summary(result: &AnalysisResult) -> String {
    let program = match result.programs.first() {
        Some(p) => p,
        None => return String::new(),
    };
    let mut rows = String::new();
    rows.push_str(&format!(
        "<div class=\"summary-title\">Program: {}</div>",
        html_escape(&program.program_id)
    ));
    rows.push_str(&format!(
        "<div class=\"summary-meta\">{} paragraphs · {} files</div>",
        program.paragraphs.len(),
        program.files.len()
    ));
    for para in program.paragraphs.iter().take(12) {
        rows.push_str(&format!(
            "<div class=\"summary-row\"><span>{}</span><span>L{}</span></div>",
            html_escape(&para.name),
            para.span.line
        ));
    }
    if program.paragraphs.len() > 12 {
        rows.push_str(&format!(
            "<div class=\"summary-more\">+{} more paragraphs</div>",
            program.paragraphs.len() - 12
        ));
    }
    format!("<div class=\"cobol-summary\">{rows}</div>")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
