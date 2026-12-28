//! Shared endpoint validation and escaping. No configuration or transport dependency.
use std::net::Ipv4Addr;
pub fn address(url: &str) -> Option<Ipv4Addr> {
    let ip = url
        .strip_prefix("ssh://")
        .unwrap_or(url)
        .parse::<Ipv4Addr>()
        .ok()?;
    ip.is_private().then_some(ip)
}
pub fn is_ssh(url: &str) -> bool {
    address(url).is_some()
}
pub const BAD_URL: &str = "Адрес вида https://host:порт";
pub(crate) fn endpoint(url: &str) -> Result<(&str, u16, bool), &'static str> {
    let (scheme, address) = url.split_once("://").ok_or(BAD_URL)?;
    let secure = match scheme {
        "https" => true,
        "http" => false,
        _ => return Err(BAD_URL),
    };
    let address = address.strip_suffix('/').unwrap_or(address);
    let (host, port) = match address.split_once(':') {
        Some((host, port)) => (
            host,
            port.parse::<u16>()
                .ok()
                .filter(|n| *n != 0)
                .ok_or(BAD_URL)?,
        ),
        None => (address, if secure { 443 } else { 80 }),
    };
    if host.len() > 253
        || host.split('.').any(|s| {
            s.is_empty()
                || s.len() > 63
                || s.starts_with('-')
                || s.ends_with('-')
                || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return Err(BAD_URL);
    }
    let host = if host.eq_ignore_ascii_case("localhost") && !secure {
        "127.0.0.1"
    } else {
        host
    };
    if !secure && host != "127.0.0.1" {
        return Err("HTTP только для 127.0.0.1");
    }
    Ok((host, port, secure))
}

pub fn validate_url(url: &str) -> Result<(), &'static str> {
    if is_ssh(url) {
        return Ok(());
    }
    endpoint(url).map(|_| ())
}

pub(crate) fn public_domain(host: &str) -> bool {
    let tld = host.rsplit('.').next().unwrap_or("");
    host.len() <= 253
        && host.contains('.')
        && tld.len() >= 2
        && tld.as_bytes()[0].is_ascii_alphabetic()
        && !matches!(
            tld,
            "local" | "lan" | "home" | "arpa" | "localhost" | "internal"
        )
        && host.split('.').all(|s| {
            !s.is_empty()
                && s.len() <= 63
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}
pub(crate) fn segment(name: &str) -> Result<String, &'static str> {
    use std::fmt::Write;
    if matches!(name, "" | "." | "..") || name.len() > 1024 || name.chars().any(char::is_control) {
        return Err("Некорректная группа");
    }
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char)
        } else {
            write!(out, "%{b:02X}").unwrap()
        }
    }
    Ok(out)
}
