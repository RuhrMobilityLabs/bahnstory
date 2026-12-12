//! Client IP extraction. The IP is used only in memory for rate limiting and, as keyed
//! hash, to deduplicate flags. It is never stored or logged.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};

use crate::AppState;

#[derive(Debug, Clone, Copy)]
pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| addr.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        if state.config.trust_proxy
            && let Some(forwarded) = parts.headers.get("x-forwarded-for").and_then(|v| v.to_str().ok())
            && let Some(ip) = last_forwarded(forwarded)
        {
            return Ok(ClientIp(ip));
        }
        Ok(ClientIp(peer))
    }
}

/// The last entry was appended by the trusted proxy and is the address it saw.
fn last_forwarded(header: &str) -> Option<IpAddr> {
    header.rsplit(',').next().map(str::trim).and_then(|s| s.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::last_forwarded;

    #[test]
    fn takes_last_entry() {
        assert_eq!(last_forwarded("1.1.1.1, 203.0.113.9"), Some("203.0.113.9".parse().unwrap()));
        assert_eq!(last_forwarded("2001:db8::1"), Some("2001:db8::1".parse().unwrap()));
        assert_eq!(last_forwarded("garbage"), None);
    }
}
