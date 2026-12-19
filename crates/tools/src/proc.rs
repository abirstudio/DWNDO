//! Network settings shared with the media-server checks: the chosen proxy, DNS and network
//! adapter from Options, which the app shares as they change and [`crate::servers`] reads.

use std::sync::RwLock;

/// Options -> Proxy / Socks -> Network adapter (#35) for the media-server checks; the app shares
/// it as it changes ([`set_route`]).
static ROUTE: RwLock<mdm_engine::Route> = RwLock::new(mdm_engine::Route::Any);
/// Options -> Connection -> DNS (#36): what the media-server checks look names up with.
static DNS: RwLock<Option<mdm_engine::DnsChoice>> = RwLock::new(None);
/// Options -> Proxy / Socks (#363): the proxy the media-server checks use.
static PROXY: RwLock<mdm_engine::Proxy> = RwLock::new(mdm_engine::Proxy::None);

/// The network adapter the media-server checks go through (the app's setting).
pub fn set_route(route: mdm_engine::Route) {
    if *ROUTE.read().unwrap() != route {
        *ROUTE.write().unwrap() = route;
    }
}

pub fn route() -> mdm_engine::Route {
    ROUTE.read().unwrap().clone()
}

/// The DNS the media-server checks look names up with (the app's setting; the system's until
/// set).
pub fn set_dns(dns: mdm_engine::DnsChoice) {
    if DNS.read().unwrap().as_ref() != Some(&dns) {
        *DNS.write().unwrap() = Some(dns);
    }
}

pub fn dns() -> mdm_engine::DnsChoice {
    DNS.read().unwrap().clone().unwrap_or_default()
}

/// The proxy the media-server checks go through (the app's setting).
pub fn set_proxy(proxy: mdm_engine::Proxy) {
    if *PROXY.read().unwrap() != proxy {
        *PROXY.write().unwrap() = proxy;
    }
}

pub fn proxy() -> mdm_engine::Proxy {
    PROXY.read().unwrap().clone()
}
