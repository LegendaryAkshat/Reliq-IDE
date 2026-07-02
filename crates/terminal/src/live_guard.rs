//! Opt-in guard for examples/tests that open real TN3270 sessions.

/// Abort unless the operator explicitly opted into live 3270 I/O.
pub fn require_live_3270(example: &str) {
    if std::env::var("RELIQ_LIVE_3270").ok().as_deref() == Some("1") {
        return;
    }
    eprintln!(
        "Skipping live mainframe I/O for `{example}`.\n\
         Set RELIQ_LIVE_3270=1 to run once against your emulator.\n\
         (Unit tests in --lib do not need this and never connect.)"
    );
    std::process::exit(0);
}
