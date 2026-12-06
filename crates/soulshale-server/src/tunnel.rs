//! Keeps the tunnel (#673) in line with `tunnel.*`: started when it is turned on, restarted
//! when the relay, the name, the fingerprint or the pinned relay change, stopped when it is turned off. Off,
//! nothing runs.

use std::path::Path;

use soulshale_config::Config;
use soulshale_net::tunnel::{Tunnel, TunnelSettings};

use crate::net::NetState;

/// Starts, restarts or stops the tunnel to match the configuration.
pub(crate) fn apply(net: &mut NetState, config: &Config, dir: &Path) {
    let rules = &config.server.tunnel;
    if !rules.enabled {
        if net.tunnel.take().is_some() {
            log::info!("Tunnel off");
        }
        return;
    }
    let settings = TunnelSettings {
        relay: rules.relay.trim().to_owned(),
        name: rules.name.trim().to_ascii_lowercase(),
        fingerprint: rules.relay_fingerprint.trim().to_owned(),
        pin: rules.relay_pin.trim().to_ascii_lowercase(),
        dir: dir.to_owned(),
        software: format!("Desperado {}", env!("CARGO_PKG_VERSION")),
    };
    if net
        .tunnel
        .as_ref()
        .is_some_and(|t| t.settings() == &settings)
    {
        return;
    }
    // The old connection closes before the new one starts.
    net.tunnel = None;
    log::info!("Tunnel: connecting to {}", settings.relay);
    match Tunnel::start(&net.network.stream_acceptor(), settings) {
        Ok(tunnel) => net.tunnel = Some(tunnel),
        Err(e) => log::error!("Tunnel: {e}"),
    }
}
