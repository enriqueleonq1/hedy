use std::process::Command;

use crate::application::ports::NetworkProbe;
use crate::domain::network::{VpnState, is_tunnel, route_interface};

/// Asks the system which interface reaches the Internet: `ip route get` on
/// Linux (it follows the policy routing WireGuard and Proton use), `route -n
/// get` on macOS. Nothing is sent: the kernel only says where it would go.
/// Elsewhere, or when the command fails, no VPN is detected.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemNetworkProbe;

/// A public address; only its route is looked up.
const PROBE_ADDRESS: &str = "1.1.1.1";

impl NetworkProbe for SystemNetworkProbe {
    fn vpn(&self) -> VpnState {
        let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
            ("route", &["-n", "get", PROBE_ADDRESS])
        } else {
            ("ip", &["route", "get", PROBE_ADDRESS])
        };
        let Some(interface) = Command::new(program)
            .args(args)
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| route_interface(&String::from_utf8_lossy(&out.stdout)))
        else {
            return VpnState::default();
        };
        let sys = std::path::Path::new("/sys/class/net").join(&interface);
        let kind = std::fs::read_to_string(sys.join("type"))
            .ok()
            .and_then(|t| t.trim().parse().ok());
        let devtype = std::fs::read_to_string(sys.join("uevent"))
            .ok()
            .and_then(|u| {
                u.lines()
                    .find_map(|l| l.strip_prefix("DEVTYPE=").map(str::to_owned))
            });
        VpnState {
            active: is_tunnel(&interface, kind, devtype.as_deref()),
            interface: Some(interface),
        }
    }
}
