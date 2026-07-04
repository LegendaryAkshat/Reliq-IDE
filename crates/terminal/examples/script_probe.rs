//! Minimal persistent s3270 probe (requires RELIQ_LIVE_3270=1).
use reliq_terminal::require_live_3270;
use reliq_terminal::s3270::PersistentSession;

fn main() {
    require_live_3270("script_probe");
    let mut s = PersistentSession::open().expect("open");
    s.connect("127.0.0.1", 3270).expect("connect");
    eprintln!("[probe] connected, waiting for input field…");
    s.wait_input_field(30).ok();
    let snap = s.snapshot().expect("snapshot");
    eprintln!("[probe] screen:\n{}", snap.joined_text());
    eprintln!("[probe] sending Enter…");
    let snap2 = s.send_aid("[ENTER]").expect("enter");
    eprintln!("[probe] after Enter:\n{}", snap2.joined_text());
}
