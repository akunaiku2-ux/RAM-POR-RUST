//! Allowlist host dan penjaga alamat privat (anti-SSRF).
//!
//! Pemeriksaan dilakukan pada teks URL **dan** pada alamat hasil resolusi, agar
//! alamat yang diperiksa adalah alamat yang benar-benar dipakai.

use std::net::IpAddr;

use url::Url;

use crate::error::NetError;

/// Host resmi RAMA.
pub const RAMA_HOST: &str = "rama.unimal.ac.id";
/// Host resmi Portal Akademik.
pub const PORTAL_HOST: &str = "portal.unimal.ac.id";

/// Daftar host yang diizinkan, dengan pencocokan label penuh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostAllowlist {
    exact: Vec<String>,
    suffixes: Vec<String>,
}

impl HostAllowlist {
    /// Allowlist dari host eksak dan pola `*.domain`.
    #[must_use]
    pub fn new(exact: &[&str], suffixes: &[&str]) -> Self {
        Self {
            exact: exact.iter().map(|h| h.to_ascii_lowercase()).collect(),
            suffixes: suffixes.iter().map(|h| h.to_ascii_lowercase()).collect(),
        }
    }

    /// Hanya `rama.unimal.ac.id` beserta subdomain `*.rama.unimal.ac.id`.
    #[must_use]
    pub fn rama_only() -> Self {
        Self::new(&[RAMA_HOST], &[])
    }

    /// Portal Akademik saja (cookie & redirect tidak boleh keluar).
    #[must_use]
    pub fn portal_only() -> Self {
        Self::new(&[PORTAL_HOST], &[])
    }

    /// Host lolos bila sama persis, atau berupa subdomain label penuh.
    #[must_use]
    pub fn allows(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        if host.is_empty() {
            return false;
        }
        if self.exact.iter().any(|allowed| allowed == &host) {
            return true;
        }
        self.suffixes
            .iter()
            .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
    }
}

/// `true` bila host berupa literal IP (IPv4/IPv6, termasuk bentuk bertanda kurung).
#[must_use]
pub fn is_ip_literal(host: &str) -> bool {
    let cleaned = host.trim_start_matches('[').trim_end_matches(']');
    cleaned.parse::<IpAddr>().is_ok()
}

/// `true` bila alamat termasuk loopback, privat, link-local, CGNAT, multicast,
/// unspecified, atau IPv4-mapped dari rentang tersebut.
#[must_use]
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                // 100.64.0.0/10 (CGNAT)
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
                // 0.0.0.0/8
                || octets[0] == 0
                // 198.18.0.0/15 (benchmark)
                || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() {
                return true;
            }
            let segments = v6.segments();
            // fc00::/7 unique local
            if (segments[0] & 0xfe00) == 0xfc00 {
                return true;
            }
            // fe80::/10 link local
            if (segments[0] & 0xffc0) == 0xfe80 {
                return true;
            }
            match v6.to_ipv4_mapped() {
                Some(mapped) => is_forbidden_ip(IpAddr::V4(mapped)),
                None => false,
            }
        }
    }
}

/// Aturan skema yang dipakai saat validasi URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemePolicy {
    /// Hanya `https` (bawaan).
    HttpsOnly,
    /// `https` selalu boleh; `http` boleh hanya bila pengguna telah menyetujui.
    AllowInsecureIfConsented { consent: bool },
}

/// Validasi URL: skema, userinfo, port, literal IP, dan allowlist host.
pub fn validate_url(
    raw: &str,
    allowlist: &HostAllowlist,
    policy: SchemePolicy,
) -> Result<Url, NetError> {
    let url = Url::parse(raw).map_err(|err| NetError::InvalidUrl {
        reason: err.to_string(),
    })?;
    let scheme = url.scheme().to_ascii_lowercase();
    let insecure_allowed = matches!(
        policy,
        SchemePolicy::AllowInsecureIfConsented { consent: true }
    );
    match scheme.as_str() {
        "https" => {}
        "http" if insecure_allowed => {}
        other => {
            return Err(NetError::SchemeNotAllowed {
                scheme: other.to_owned(),
            });
        }
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(NetError::UserInfoPresent);
    }
    let host = url
        .host_str()
        .ok_or(NetError::InvalidUrl {
            reason: "host kosong".to_owned(),
        })?
        .to_ascii_lowercase();
    if is_ip_literal(&host) {
        return Err(NetError::IpLiteralHost);
    }
    if !allowlist.allows(&host) {
        return Err(NetError::HostNotAllowed { host });
    }
    let default_port = if scheme == "https" { 443 } else { 80 };
    if let Some(port) = url.port() {
        if port != default_port {
            return Err(NetError::PortNotAllowed { port });
        }
    }
    Ok(url)
}

/// Meningkatkan URL `http://rama.unimal.ac.id` menjadi `https://` sebelum dipakai.
#[must_use]
pub fn upgrade_rama_scheme(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("http://") {
        if rest.starts_with(RAMA_HOST) {
            return format!("https://{}", &raw["http://".len()..]);
        }
    }
    raw.to_owned()
}

/// Memeriksa seluruh alamat hasil resolusi; satu saja terlarang → ditolak.
pub fn check_resolved_addrs(addrs: &[IpAddr]) -> Result<(), NetError> {
    for addr in addrs {
        if is_forbidden_ip(*addr) {
            return Err(NetError::PrivateAddressBlocked {
                addr: addr.to_string(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_exact_host_only() {
        let allow = HostAllowlist::rama_only();
        assert!(allow.allows("rama.unimal.ac.id"));
        assert!(allow.allows("RAMA.UNIMAL.AC.ID"));
        assert!(!allow.allows("unimal.ac.id.evil.example"));
        assert!(!allow.allows("evilrama.unimal.ac.id"));
        assert!(!allow.allows("rama.unimal.ac.id.evil.example"));
    }

    #[test]
    fn suffix_matching_is_label_aware() {
        let allow = HostAllowlist::new(&[], &["unimal.ac.id"]);
        assert!(allow.allows("rama.unimal.ac.id"));
        assert!(allow.allows("unimal.ac.id"));
        assert!(!allow.allows("xunimal.ac.id"));
    }

    #[test]
    fn dl02_evil_domain_rejected() {
        let allow = HostAllowlist::rama_only();
        let err = validate_url(
            "https://unimal.ac.id.evil.example/1/a.pdf",
            &allow,
            SchemePolicy::HttpsOnly,
        );
        assert!(matches!(err, Err(NetError::HostNotAllowed { .. })));
    }

    #[test]
    fn dl01_localhost_redirect_target_rejected() {
        let allow = HostAllowlist::rama_only();
        let err = validate_url(
            "https://127.0.0.1/a.pdf",
            &allow,
            SchemePolicy::HttpsOnly,
        );
        assert!(matches!(err, Err(NetError::IpLiteralHost)));
    }

    #[test]
    fn http_rejected_without_consent() {
        let allow = HostAllowlist::portal_only();
        let err = validate_url(
            "http://portal.unimal.ac.id/",
            &allow,
            SchemePolicy::AllowInsecureIfConsented { consent: false },
        );
        assert!(matches!(err, Err(NetError::SchemeNotAllowed { .. })));
        assert!(
            validate_url(
                "http://portal.unimal.ac.id/",
                &allow,
                SchemePolicy::AllowInsecureIfConsented { consent: true },
            )
            .is_ok()
        );
    }

    #[test]
    fn userinfo_and_custom_port_rejected() {
        let allow = HostAllowlist::rama_only();
        assert!(matches!(
            validate_url(
                "https://user:pass@rama.unimal.ac.id/x",
                &allow,
                SchemePolicy::HttpsOnly
            ),
            Err(NetError::UserInfoPresent)
        ));
        assert!(matches!(
            validate_url(
                "https://rama.unimal.ac.id:8443/x",
                &allow,
                SchemePolicy::HttpsOnly
            ),
            Err(NetError::PortNotAllowed { .. })
        ));
        assert!(
            validate_url(
                "https://rama.unimal.ac.id:443/x",
                &allow,
                SchemePolicy::HttpsOnly
            )
            .is_ok()
        );
    }

    #[test]
    fn private_ranges_are_blocked() {
        for raw in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.1.1",
            "172.16.5.4",
            "169.254.1.1",
            "100.64.0.1",
            "0.0.0.0",
            "224.0.0.1",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.0.1",
        ] {
            let ip: IpAddr = raw.parse().expect("ip");
            assert!(is_forbidden_ip(ip), "{raw} seharusnya diblokir");
        }
        let public: IpAddr = "103.28.1.1".parse().expect("ip");
        assert!(!is_forbidden_ip(public));
        assert!(check_resolved_addrs(&[public]).is_ok());
        assert!(check_resolved_addrs(&[public, "10.0.0.1".parse().expect("ip")]).is_err());
    }

    #[test]
    fn rama_scheme_is_upgraded() {
        assert_eq!(
            upgrade_rama_scheme("http://rama.unimal.ac.id/id/eprint/3/1/a.pdf"),
            "https://rama.unimal.ac.id/id/eprint/3/1/a.pdf"
        );
        assert_eq!(
            upgrade_rama_scheme("https://rama.unimal.ac.id/a.pdf"),
            "https://rama.unimal.ac.id/a.pdf"
        );
        assert_eq!(
            upgrade_rama_scheme("http://example.invalid/a.pdf"),
            "http://example.invalid/a.pdf"
        );
    }
}
