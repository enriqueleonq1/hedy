//! The VPN watch while the app runs (docs/decisions.md §63): a task that
//! needs a VPN stops as soon as it goes. API agents also check before every
//! request; this is what stops an agent's own CLI mid-turn.

use std::time::Duration;

use hedy_core::application::Hedy;

/// How often the route is asked; only while a task that needs a VPN runs.
const EVERY: Duration = Duration::from_secs(2);

pub fn start(hedy: &Hedy) {
    let hedy = hedy.clone();
    let _ = std::thread::Builder::new()
        .name("hedy-vpn-watch".into())
        .spawn(move || {
            loop {
                std::thread::sleep(EVERY);
                let _ = hedy.enforce_vpn();
            }
        });
}
