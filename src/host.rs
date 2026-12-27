//! The hosts an application trusts besides its own, and the issuer it is under each of them.

use url::Url;

/// The hosts besides the one in `APP_URL` that requests may name, written as for the framework's `trust_hosts`.
///
/// An authorization server and the endpoint its tokens are for have to agree on both what is trusted and how an
/// [issuer](Self::issuer) is written: a token bound to `https://shop.example` opens nothing for an endpoint that
/// calls itself `https://shop.example:443`. So both ask this type.
///
/// Trusting no host is the default.
///
/// ```
/// use laravel_rust_support::TrustedHosts;
///
/// let hosts = TrustedHosts::new(["shop.example.com", "*.tenants.example.com"]);
///
/// assert!(hosts.trusts("Shop.Example.com:8443"));
/// assert!(hosts.trusts("a.tenants.example.com"));
/// assert!(!hosts.trusts("tenants.example.com"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct TrustedHosts(List);

#[derive(Debug, Clone)]
enum List {
    /// These hosts, as [`bare_host`] writes them, and `*.` and a name for its subdomains.
    Only(Vec<String>),
    /// Every host, for `*`.
    Every,
}

impl Default for List {
    fn default() -> Self {
        Self::Only(Vec::new())
    }
}

impl TrustedHosts {
    /// Trusts `hosts`: a name such as `shop.example.com`, `*.example.com` for every subdomain of `example.com`, or `*`
    /// for every host. The case and a port don't count. An IPv6 address is written in its shortest form, with or
    /// without its brackets, and a name outside ASCII in Punycode, as clients send it.
    #[must_use]
    pub fn new(hosts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let hosts: Vec<String> = hosts.into_iter().map(Into::into).collect();
        if hosts.iter().any(|host| host == "*") {
            return Self(List::Every);
        }

        Self(List::Only(hosts.iter().map(|host| bare_host(host)).collect()))
    }

    /// Whether `host`, as a `Host` header names it, is one of these. A port doesn't count, and what holds more than a
    /// host and a port, such as user info, is never trusted.
    #[must_use]
    pub fn trusts(&self, host: &str) -> bool {
        if host.is_empty() || host.contains(['@', '/', '\\', '?', '#']) || host.contains(char::is_whitespace) {
            return false;
        }

        match &self.0 {
            List::Every => true,
            List::Only(trusted) => {
                let host = bare_host(host);
                trusted.iter().any(|trusted| covers(trusted, &host))
            }
        }
    }

    /// The issuer the application is for a request to `requested`, a URL of the application as the request named it.
    ///
    /// It is `app_url` without a trailing slash, unless the request names another host trusted here. Then it is
    /// `app_url`'s scheme and that host, in lower case and without the dot that may end it, with the port the request
    /// named unless it is the scheme's own. So each host has exactly one issuer (RFC 8414 §2 compares them as text).
    ///
    /// ```
    /// use laravel_rust_support::TrustedHosts;
    ///
    /// let hosts = TrustedHosts::new(["*.tenants.example"]);
    /// let app_url = "https://app.example/";
    ///
    /// assert_eq!(hosts.issuer(app_url, "http://A.Tenants.Example./"), "https://a.tenants.example");
    /// assert_eq!(hosts.issuer(app_url, "https://elsewhere.example/"), "https://app.example");
    /// ```
    #[must_use]
    pub fn issuer(&self, app_url: &str, requested: &str) -> String {
        self.trusted_issuer(app_url, requested)
            .unwrap_or_else(|| app_url.trim_end_matches('/').to_owned())
    }

    /// The issuer under the host `requested` names, or none when it is `app_url`'s, untrusted or unreadable.
    fn trusted_issuer(&self, app_url: &str, requested: &str) -> Option<String> {
        let app = Url::parse(app_url).ok()?;
        let requested = Url::parse(requested).ok()?;
        let host = requested.host_str()?;
        if bare_host(app.host_str()?) == bare_host(host) || !self.trusts(host) {
            return None;
        }

        let scheme = app.scheme();
        let host = host.strip_suffix('.').unwrap_or(host);
        // `requested` may have come over another scheme, as behind a proxy that ends TLS.
        let port = requested.port().filter(|port| Some(*port) != default_port(scheme));

        Some(port.map_or_else(
            || format!("{scheme}://{host}"),
            |port| format!("{scheme}://{host}:{port}"),
        ))
    }
}

/// `host` as two hosts are compared: in lower case, without a port, without an IPv6 address's brackets and without the
/// one dot that may end a name.
///
/// ```
/// use laravel_rust_support::bare_host;
///
/// assert_eq!(bare_host("Shop.Example.com.:8443"), "shop.example.com");
/// assert_eq!(bare_host("[::1]:8443"), "::1");
/// ```
#[must_use]
pub fn bare_host(host: &str) -> String {
    let host = without_port(host);
    let host = host
        .strip_prefix('[')
        .and_then(|address| address.strip_suffix(']'))
        .unwrap_or(host);

    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

/// `host` without the port after it, as in `shop.example.com:8443` or `[::1]:8443`. An IPv6 address without brackets
/// has none.
fn without_port(host: &str) -> &str {
    if host.starts_with('[') {
        return host.find(']').map_or(host, |closing_bracket| &host[..=closing_bracket]);
    }

    match host.split_once(':') {
        Some((name, port)) if !port.contains(':') => name,
        _ => host,
    }
}

/// Whether `trusted`, a name or `*.` and a name for its subdomains, covers `host`.
fn covers(trusted: &str, host: &str) -> bool {
    match trusted.strip_prefix("*.") {
        Some(parent) => host
            .strip_suffix(parent)
            .is_some_and(|subdomain| subdomain.len() > 1 && subdomain.ends_with('.')),
        None => host == trusted,
    }
}

fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "https" => Some(443),
        "http" => Some(80),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_URL: &str = "https://app.example/";

    #[test]
    fn a_host_is_trusted_by_its_name_or_as_a_subdomain_of_one() {
        let hosts = TrustedHosts::new(["MCP.example.org:8443", "*.tenants.example", "[::2]:8443", "::3"]);

        for trusted in [
            "mcp.example.org",
            "MCP.Example.org.",
            "mcp.example.org:80",
            "a.tenants.example",
            "a.b.tenants.example:8443",
            "[::2]",
            "::2",
            "[::3]:80",
        ] {
            assert!(hosts.trusts(trusted), "{trusted}");
        }
        for untrusted in [
            "example.org",
            "sub.mcp.example.org",
            "mcp.example.org..",
            "tenants.example",
            ".tenants.example",
            "eviltenants.example",
            "a.tenants.example.evil.example",
            "[::1]",
            "",
        ] {
            assert!(!hosts.trusts(untrusted), "{untrusted}");
        }
    }

    #[test]
    fn a_star_trusts_every_host_and_the_default_none() {
        assert!(TrustedHosts::new(["shop.example", "*"]).trusts("anything.example"));
        assert!(!TrustedHosts::default().trusts("app.example"));
    }

    #[test]
    fn what_is_more_than_a_host_is_never_trusted() {
        for hosts in [TrustedHosts::new(["*.example"]), TrustedHosts::new(["*"])] {
            assert!(hosts.trusts("app.example"));
            for not_a_host in [
                "evil@app.example",
                "evil/app.example",
                r"evil\app.example",
                "evil?app.example",
                "evil#app.example",
                "evil app.example",
            ] {
                assert!(!hosts.trusts(not_a_host), "{not_a_host}");
            }
        }
    }

    #[test]
    fn a_trusted_host_is_its_own_issuer_written_one_way() {
        let hosts = TrustedHosts::new(["*.tenants.example", "Shop.Example:8443", "xn--mnchen-3ya.example"]);

        for (requested, issuer) in [
            ("https://a.tenants.example/", "https://a.tenants.example"),
            ("https://A.Tenants.Example./", "https://a.tenants.example"),
            ("http://a.tenants.example/", "https://a.tenants.example"),
            ("https://a.tenants.example:443/", "https://a.tenants.example"),
            ("http://a.tenants.example:443/", "https://a.tenants.example"),
            ("http://a.tenants.example:80/", "https://a.tenants.example"),
            ("https://a.tenants.example:8443/", "https://a.tenants.example:8443"),
            ("https://evil@a.tenants.example/", "https://a.tenants.example"),
            ("https://shop.example/", "https://shop.example"),
            ("https://münchen.example/", "https://xn--mnchen-3ya.example"),
        ] {
            assert_eq!(hosts.issuer(APP_URL, requested), issuer, "{requested}");
        }
    }

    #[test]
    fn an_ipv6_address_is_trusted_with_or_without_brackets_and_its_issuer_has_them() {
        for trusted in ["::1", "[::1]", "[::1]:8443"] {
            let loopback = TrustedHosts::new([trusted]);

            assert_eq!(loopback.issuer(APP_URL, "https://[::1]/"), "https://[::1]", "{trusted}");
            assert_eq!(
                loopback.issuer(APP_URL, "https://[0:0:0:0:0:0:0:1]:8443/"),
                "https://[::1]:8443",
                "{trusted}"
            );
        }
    }

    #[test]
    fn a_host_that_isnt_trusted_gets_app_urls_issuer() {
        let hosts = TrustedHosts::new(["*.tenants.example"]);

        for requested in [
            "https://app.example/",
            "https://tenants.example/",
            "https://eviltenants.example/",
            "https://a.tenants.example.evil.example/",
            "https://a.tenants.example@evil.example/",
            "https://.tenants.example/",
            "http://localhost:8000/",
            "https://[::1]/",
            "not a URL",
        ] {
            assert_eq!(hosts.issuer(APP_URL, requested), "https://app.example", "{requested}");
        }
        assert_eq!(
            TrustedHosts::default().issuer(APP_URL, "https://a.tenants.example/"),
            "https://app.example"
        );
    }

    #[test]
    fn the_applications_own_host_keeps_app_url_as_it_is_written() {
        let every = TrustedHosts::new(["*"]);

        for (app_url, requested, issuer) in [
            (
                "http://localhost:8000",
                "http://LOCALHOST:8000/",
                "http://localhost:8000",
            ),
            (APP_URL, "http://app.example./", "https://app.example"),
            (APP_URL, "https://app.example:8443/", "https://app.example"),
            (APP_URL, "https://anything.example/", "https://anything.example"),
        ] {
            assert_eq!(every.issuer(app_url, requested), issuer, "{requested}");
        }
    }
}
