//! Extension → engine registry (mirrors `estate_engine/registry.py`).

pub fn engine_for_extension(ext: &str) -> &'static str {
    match ext.trim_start_matches('.').to_lowercase().as_str() {
        "cbl" | "cob" | "cobol" | "sqb" | "cpy" => "cobol",
        "jcl" | "prc" | "proc" => "jcl",
        "sql" | "sqi" | "ddl" | "dcl" => "sql",
        "sh" | "bash" | "run" | "bat" => "shell",
        "py" => "python",
        "cfg" | "ini" | "prm" | "clc" => "config",
        "vbs" | "hta" => "script",
        "bms" => "bms",
        "dbd" | "psb" => "ims",
        "csd" => "csd",
        "idcams" => "idcams",
        _ => "generic",
    }
}

pub fn analyzable_extensions() -> Vec<&'static str> {
    vec![
        "cbl", "cob", "cobol", "sqb", "cpy", "jcl", "prc", "proc", "sql", "sqi", "ddl", "dcl",
        "sh", "bash", "run", "bat", "py", "cfg", "ini", "prm", "clc", "vbs", "hta", "bms", "dbd",
        "psb", "csd", "idcams",
    ]
}
