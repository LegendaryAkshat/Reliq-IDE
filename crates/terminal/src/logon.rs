use crate::s3270::{S3270Client, wait_for_logon_screen};

/// TSO/VTAM logon automation via s3270 script API.
pub struct TsoLogon;

impl TsoLogon {
    pub fn joined_text(client: &S3270Client) -> String {
        client.screen.joined_text()
    }

    pub fn is_user_in_use(text: &str) -> bool {
        let upper = text.to_uppercase();
        upper.contains("IN USE") || upper.contains("LOGON REJECTED")
    }

    pub fn is_logon_panel(text: &str) -> bool {
        let upper = text.to_uppercase();
        upper.contains("LOGON") && text.contains("===>")
    }

    pub fn is_boot_banner(text: &str) -> bool {
        let upper = text.to_uppercase();
        upper.contains("TUR(N)KEY")
            || upper.contains("MVS 3.8")
            || upper.contains("CUU0C1")
            || (upper.contains("TK5") && upper.contains("CREDITS"))
    }

    pub fn screen_ready_text(text: &str) -> bool {
        Self::is_logon_command_screen(text)
            || Self::is_logon_panel(text)
            || Self::is_tso_ready(text)
            || text.contains("SESSION ESTABLISHED")
    }

    pub fn logon_row_snippet_text(text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() >= 23 {
            let row = lines[22].trim();
            if !row.is_empty() {
                return format!("row23: |{row}|");
            }
        }
        lines
            .iter()
            .find(|l| !l.trim().is_empty())
            .map(|l| format!("first line: |{}|", l.trim()))
            .unwrap_or_else(|| "blank screen".into())
    }

    pub fn is_logon_command_screen(text: &str) -> bool {
        let upper = text.to_uppercase();
        upper.contains("ENTER LOGON OR LOGOFF") || Self::is_logon_panel(text)
    }

    pub fn needs_password(text: &str) -> bool {
        text.to_uppercase().contains("PASSWORD")
    }

    pub fn is_tso_ready(text: &str) -> bool {
        let upper = text.to_uppercase();
        (upper.contains("READY") && !upper.contains("NOT READY"))
            || upper.contains("SESSION ESTABLISHED")
            || upper.contains("LOGON RECONNECT SUCCESSFUL")
            || text.contains("***")
    }

    pub fn is_error_loop(text: &str) -> bool {
        let upper = text.to_uppercase();
        upper.contains("IKTXLOG") || upper.contains("IF LOOPING") || upper.contains("TGET RC=")
    }

    pub fn reconnect_command(user: &str) -> String {
        format!("LOGON {user} RECONNECT")
    }

    fn send_pf3(client: &mut S3270Client) -> Result<(), String> {
        client.send_aid("[PF3]")
    }

    /// Drive a full TSO logon: userid then password, with RECONNECT when userid is already in use.
    pub fn run(client: &mut S3270Client, user: &str, password: &str) -> Result<(), String> {
        wait_for_logon_screen(client, 30_000)?;
        let mut reconnect_attempted = false;

        for _ in 0..15 {
            client.refresh()?;
            let text = Self::joined_text(client);

            if Self::is_tso_ready(&text) {
                if text.contains("SESSION ESTABLISHED")
                    && !text.contains("***")
                    && !text.to_uppercase().contains("READY")
                {
                    client.send_aid("[ENTER]")?;
                    continue;
                }
                return Ok(());
            }

            if Self::is_error_loop(&text) {
                Self::send_pf3(client)?;
                continue;
            }

            if text.contains("INVALID KEYWORD") || text.contains("IKJ56703A") {
                if text.contains("INVALID CURRENT PASSWORD") {
                    return Err(format!(
                        "TSO rejected password for {user}. Verify password and retry.\n{text}"
                    ));
                }
                return Err(format!(
                    "TSO rejected LOGON command. Close other HERC01 sessions, then retry.\n{text}"
                ));
            }

            if Self::needs_password(&text) {
                client.type_in_command_field(password)?;
                client.send_aid("[ENTER]")?;
                continue;
            }

            if Self::is_user_in_use(&text) && !reconnect_attempted {
                reconnect_attempted = true;
                client.type_in_command_field(&Self::reconnect_command(user))?;
                client.send_aid("[ENTER]")?;
                continue;
            }

            if Self::is_logon_command_screen(&text) && !Self::is_user_in_use(&text) {
                client.type_in_command_field(user)?;
                client.send_aid("[ENTER]")?;
                continue;
            }

            if text.contains("IKT00405I") {
                client.send_aid("[ENTER]")?;
                continue;
            }

            client.wait_unlock().ok();
        }

        client.refresh()?;
        let final_text = Self::joined_text(client);
        if Self::is_tso_ready(&final_text) {
            Ok(())
        } else {
            Err(format!(
                "TSO logon did not reach READY (user={user}). Screen:\n{final_text}"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnect_command_format() {
        assert_eq!(
            TsoLogon::reconnect_command("HERC01"),
            "LOGON HERC01 RECONNECT"
        );
    }

    #[test]
    fn detects_in_use() {
        assert!(TsoLogon::is_user_in_use(
            "IKJ56425I LOGON REJECTED, USERID HERC01 IN USE"
        ));
    }

    #[test]
    fn detects_logon_panel_case_insensitive() {
        assert!(TsoLogon::is_logon_panel("Logon ===>"));
        assert!(TsoLogon::is_logon_panel("LOGON ===>"));
    }
}
