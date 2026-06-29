//! Dataset API routes (mirrors `/datasets` endpoints).

use serde_json::{json, Value};

pub fn handle_datasets_route(parts: &[&str], method: &str, _body: Option<Value>) -> Result<Value, String> {
    if parts.len() == 2 {
        return Ok(json!({
            "datasets": [
                {"name": "IBMUSER.COBOL.SRC", "dsorg": "PO", "recfm": "FB", "lrecl": 80},
                {"name": "IBMUSER.JCL.CNTL", "dsorg": "PO", "recfm": "FB", "lrecl": 80},
                {"name": "IBMUSER.TEST.DATA", "dsorg": "PS", "recfm": "FB", "lrecl": 133}
            ],
            "denied_patterns": []
        }));
    }

    if parts.len() == 4 && parts[3] == "members" {
        let dataset_name = parts[2].to_uppercase();
        let members = if dataset_name.contains("COBOL") {
            json!([
                {"name": "HELLO", "version": "01.00", "changed": "2026/06/29 12:00:00", "size": 25},
                {"name": "CUSTOMER", "version": "01.02", "changed": "2026/06/29 15:00:00", "size": 88}
            ])
        } else if dataset_name.contains("JCL") {
            json!([
                {"name": "ALLOCATE", "version": "01.00", "changed": "2026/06/29 10:00:00", "size": 12},
                {"name": "COMPILE", "version": "01.01", "changed": "2026/06/29 11:30:00", "size": 45}
            ])
        } else {
            json!([])
        };
        return Ok(json!({ "members": members }));
    }

    if parts.len() == 4 && parts[3] == "canonical" {
        let dataset_name = parts[2].to_uppercase();
        if method == "GET" {
            let content = dataset_content(&dataset_name);
            return Ok(json!({
                "content": content,
                "content_etag": "etag-session-hash-123",
                "mtime_token": "2026-06-29T15:00:00Z"
            }));
        }
        return Ok(json!({ "status": "saved" }));
    }

    if parts.len() == 3 {
        let content = dataset_content(&parts[2].to_uppercase());
        return Ok(json!({ "content": content }));
    }

    Err(format!("Unknown datasets route: {}", parts.join("/")))
}

fn dataset_content(dataset_name: &str) -> &'static str {
    if dataset_name.contains("HELLO") {
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO WORLD'.\n           STOP RUN.\n"
    } else if dataset_name.contains("CUSTOMER") {
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUSTOMER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-NAME PIC X(20) VALUE 'JOHN DOE'.\n       PROCEDURE DIVISION.\n           DISPLAY 'CUSTOMER: ' WS-NAME.\n           STOP RUN.\n"
    } else if dataset_name.contains("COMPILE") {
        "//COBCOMP JOB (ACCT),CLASS=A,MSGCLASS=X\n//COBOL   EXEC PGM=IGYCRCTL\n//SYSPRINT DD SYSOUT=*\n//SYSIN    DD *\n    DISPLAY 'COMPILING...'\n/*\n"
    } else {
        "/* EMPTY DATASET */"
    }
}
