use base64::Engine as _;
use serde::Deserialize;

pub const DEFAULT_COOLDOWN_SECONDS: u64 = 30;

pub const DEFAULT_TOML: &str = "cooldown_seconds = 30\nurl_allowed_hosts = []\n";

const MAX_URL_LEN: usize = 2048;

fn default_cooldown() -> u64 {
    DEFAULT_COOLDOWN_SECONDS
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Config {
    #[serde(default = "default_cooldown")]
    pub cooldown_seconds: u64,
    #[serde(default)]
    pub url_allowed_hosts: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cooldown_seconds: DEFAULT_COOLDOWN_SECONDS,
            url_allowed_hosts: Vec::new(),
        }
    }
}

/// Parses the mod config; malformed or wrongly typed text falls back to defaults.
pub fn parse_config(text: &str) -> Config {
    toml::from_str(text).unwrap_or_default()
}

/// The lowercase host of an `http`/`https` URL, without userinfo or port.
pub fn url_host(url: &str) -> Option<String> {
    if url.is_empty() || url.len() > MAX_URL_LEN {
        return None;
    }
    if url.bytes().any(|b| b <= 0x20 || b == 0x7f) {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let host = match authority.split_once(':') {
        Some((host, port)) => {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            host
        }
        None => authority,
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b'_')
    {
        return None;
    }
    Some(host.to_owned())
}

/// Whether `url` targets a host on the allowlist (exact host or a subdomain).
/// An empty allowlist refuses every URL.
pub fn url_allowed(url: &str, allowed: &[String]) -> bool {
    let Some(host) = url_host(url) else {
        return false;
    };
    allowed.iter().any(|entry| {
        let entry = entry.trim().trim_start_matches("*.").to_ascii_lowercase();
        !entry.is_empty() && (host == entry || host.ends_with(&format!(".{entry}")))
    })
}

/// Encodes a skin URL as the base64 `textures` property value the game expects.
pub fn texture_url_value(url: &str) -> String {
    let json = serde_json::json!({
        "textures": {
            "SKIN": {
                "url": url,
            }
        }
    })
    .to_string();
    base64::engine::general_purpose::STANDARD.encode(json.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_when_text_is_empty() {
        assert_eq!(parse_config(""), Config::default());
        assert_eq!(parse_config("").cooldown_seconds, 30);
        assert!(parse_config("").url_allowed_hosts.is_empty());
    }

    #[test]
    fn parses_zero_cooldown_and_hosts() {
        let cfg = parse_config("cooldown_seconds = 0\nurl_allowed_hosts = [\"example.com\"]\n");
        assert_eq!(cfg.cooldown_seconds, 0);
        assert_eq!(cfg.url_allowed_hosts, vec!["example.com".to_owned()]);
    }

    #[test]
    fn malformed_toml_falls_back_to_defaults() {
        assert_eq!(parse_config("not = [valid"), Config::default());
        assert_eq!(parse_config("cooldown_seconds = \"thirty\""), Config::default());
    }

    #[test]
    fn url_host_normalizes_scheme_and_port() {
        assert_eq!(
            url_host("https://Example.COM:8443/a.png"),
            Some("example.com".to_owned())
        );
        assert_eq!(url_host("http://example.com"), Some("example.com".to_owned()));
        assert_eq!(url_host("HTTPS://example.com/x?y#z"), Some("example.com".to_owned()));
    }

    #[test]
    fn url_host_rejects_other_schemes_and_bad_inputs() {
        assert_eq!(url_host("ftp://example.com/a.png"), None);
        assert_eq!(url_host("javascript:alert(1)"), None);
        assert_eq!(url_host("https://example.com/a b.png"), None);
        assert_eq!(url_host("https://user:pass@example.com/a.png"), None);
        assert_eq!(url_host("https://example.com:abc/a.png"), None);
        assert_eq!(url_host(""), None);
        let too_long = format!("https://example.com/{}", "a".repeat(MAX_URL_LEN));
        assert_eq!(url_host(&too_long), None);
    }

    #[test]
    fn url_allowlist_matches_exact_and_subdomains_only() {
        let allowed = vec!["Example.COM".to_owned()];
        assert!(url_allowed("https://example.com/a.png", &allowed));
        assert!(url_allowed("https://cdn.example.com/a.png", &allowed));
        assert!(!url_allowed("https://evil-example.com/a.png", &allowed));
        assert!(!url_allowed("https://example.com.evil.org/a.png", &allowed));
        assert!(!url_allowed("https://example.com/a.png", &[]));
        assert!(!url_allowed("ftp://example.com/a.png", &allowed));
    }

    #[test]
    fn texture_url_value_is_base64_json_with_skin_url() {
        let url = "https://example.com/skin.png";
        let encoded = texture_url_value(url);
        let raw = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .expect("valid base64");
        let value: serde_json::Value = serde_json::from_slice(&raw).expect("valid json");
        assert_eq!(value["textures"]["SKIN"]["url"], url);
    }
}
