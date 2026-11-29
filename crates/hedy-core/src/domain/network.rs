//! Whether the computer reaches the Internet through a VPN, for the accounts
//! that may only work with one (docs/decisions.md §63). Hedy never runs or
//! configures a VPN: it asks the system which interface carries the traffic.

use serde::Serialize;

/// What the system says about the route to the Internet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnState {
    pub active: bool,
    /// The interface the traffic leaves by (`wg-vpn0`, `wg0`, `wlan0`),
    /// when the system said.
    pub interface: Option<String>,
}

/// Whether the interface the Internet is routed through is a tunnel.
/// `kind` is its ARPHRD type (`/sys/class/net/<if>/type` on Linux) and
/// `devtype` the `DEVTYPE` of its uevent, when known.
pub fn is_tunnel(name: &str, kind: Option<u32>, devtype: Option<&str>) -> bool {
    if devtype == Some("wireguard") {
        return true;
    }
    // NONE (WireGuard, tun), PPP (L2TP, PPTP), IPIP, IP6 tunnel, SIT, GRE.
    if kind.is_some_and(|k| matches!(k, 65534 | 512 | 768 | 769 | 776 | 778)) {
        return true;
    }
    let name = name.to_ascii_lowercase();
    [
        "wg",
        "tun",
        "tap",
        "ppp",
        "utun",
        "ipsec",
        "proton",
        "nordlynx",
        "mullvad",
        "tailscale",
        "vpn",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
}

/// The interface in `ip route get <addr>` (Linux: `… dev wlan0 …`) or
/// `route -n get <addr>` (macOS: `interface: utun3`).
pub fn route_interface(output: &str) -> Option<String> {
    let mut words = output.split_whitespace();
    while let Some(word) = words.next() {
        if word == "dev" || word == "interface:" {
            return words.next().map(str::to_owned);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_interface_of_a_route() {
        let linux = "1.1.1.1 dev wg-vpn0 table 51820 src 10.2.0.2 uid 1000 \n    cache \n";
        assert_eq!(route_interface(linux).as_deref(), Some("wg-vpn0"));
        let plain = "1.1.1.1 via 192.168.1.1 dev wlan0 src 192.168.1.20 uid 1000";
        assert_eq!(route_interface(plain).as_deref(), Some("wlan0"));
        let mac = "   route to: one.one.one.one\n  gateway: 10.2.0.1\n  interface: utun4\n";
        assert_eq!(route_interface(mac).as_deref(), Some("utun4"));
        assert_eq!(
            route_interface("RTNETLINK answers: Network is unreachable"),
            None
        );
    }

    #[test]
    fn tells_tunnels_from_ordinary_links() {
        assert!(is_tunnel("wg-vpn0", Some(65534), Some("wireguard")));
        assert!(is_tunnel("wg0", None, None));
        assert!(is_tunnel("corp0", Some(512), None), "a PPP link");
        assert!(is_tunnel("utun3", None, None));
        assert!(!is_tunnel("wlan0", Some(1), None));
        assert!(!is_tunnel("enp0s31f6", Some(1), None));
        assert!(!is_tunnel("docker0", Some(1), Some("bridge")));
    }
}
