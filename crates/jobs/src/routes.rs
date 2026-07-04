//! Job submission API routes (mirrors `/jobs` endpoints).

use serde_json::{Value, json};

pub fn handle_jobs_route(
    parts: &[&str],
    _method: &str,
    _body: Option<Value>,
) -> Result<Value, String> {
    if parts.len() == 3 && parts[2] == "submit" {
        return Ok(json!({ "job_id": "JOB01234" }));
    }
    if parts.len() == 3 && parts[2] == "submit-and-wait" {
        return Ok(json!({
            "job_id": "JOB01234",
            "job_name": "COBCOMP",
            "status": "OUTPUT",
            "return_code": "0000",
            "spool": {"JESMSGLG": "LOG DETAILS...", "SYSPRINT": "COMPILER OUTPUT..."}
        }));
    }
    if parts.len() == 2 {
        return Ok(json!({
            "jobs": [{
                "job_id": "JOB01234",
                "job_name": "COBCOMP",
                "status": "OUTPUT",
                "owner": "IBMUSER",
                "job_class": "A",
                "priority": 1,
                "rc": "0000",
                "spool_count": 2
            }]
        }));
    }
    if parts.len() == 4 && parts[3] == "dds" {
        return Ok(json!({
            "dds": [{
                "step_name": "COBOL",
                "proc_step": "COMPILE",
                "dd_name": "SYSPRINT",
                "byte_count": 8192,
                "index": 1
            }]
        }));
    }
    if parts.len() == 5 && parts[3] == "spool" {
        return Ok(json!({
            "content": "COBOL COMPILER OUTPUT - NO ERRORS ENCOUNTERED.\nSUCCESSFULLY LINK-EDITED."
        }));
    }
    Err(format!("Unknown jobs route: {}", parts.join("/")))
}
