//! OpenClash controller commands over the authenticated SSH transport.
use crate::ssh::{exec, run, METRICS};
type Result<T> = std::result::Result<T, &'static str>;
pub const PROBE_URL: &str = "https://www.gstatic.com/generate_204";
const API: &str = "Проверьте OpenClash и порт Mihomo";
pub fn check(url: &str, key: &str, group: &str) -> Result<()> {
    let group = crate::endpoint::segment(group)?;
    let cmd = format!(
        r#"{CURL}-o /dev/null "http://127.0.0.1:$port/group/{group}/delay?timeout=5000&expected=204&url=https%3A%2F%2Fwww.gstatic.com%2Fgenerate_204""#
    );
    run(url, key, &cmd, b"", 20, API)
        .and_then(controller_body)
        .map(|_| ())
}
const CURL: &str = r#"secret=$(uci -q get openclash.config.dashboard_password) || exit 1
port=$(uci -q get openclash.config.cn_port || echo 9090)
case "$port" in ''|*[!0-9]*) exit 1;; esac
printf 'Authorization: Bearer %s\n' "$secret" | curl -q --noproxy '*' -fsS --max-time 7 -w '%{http_code}' -H @- "#;
// curl -f accepts redirects. Only a final 2xx status confirms an API action.
fn controller_body(mut response: Vec<u8>) -> Result<Vec<u8>> {
    let len = response.len().checked_sub(3).ok_or(API)?;
    if !matches!(&response[len..], [b'2', b'0'..=b'9', b'0'..=b'9']) {
        return Err(API);
    }
    response.truncate(len);
    Ok(response)
}
fn snapshot() -> String {
    let code = crate::ssh_metrics::base();
    format!("{code}\nlocal v=assert(snapshot())\nio.write(json.stringify(v))\n")
}
pub fn send(url: &str, password: &str, method: &str, path: &str, body: &str) -> Result<Vec<u8>> {
    match (method, path) {
        ("GET", p) if p.starts_with("/cgi-bin/pulse-monitor") => {
            let result = crate::ssh_metrics::report(url, password, p);
            if matches!(&result, Err(e) if *e == METRICS) && p == "/cgi-bin/pulse-monitor" {
                return exec(url, password, "lua -", snapshot().as_bytes(), 16);
            }
            result
        }
        ("GET", "/proxies") => run(
            url,
            password,
            &format!("{CURL}\"http://127.0.0.1:$port/proxies\""),
            b"",
            16,
            API,
        )
        .and_then(controller_body),
        ("PUT", p)
            if p.starts_with("/proxies/")
                && p.len() > 9
                && p[9..]
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.~%".contains(&b)) =>
        {
            let cmd=format!("umask 077\nf=$(mktemp) || exit 1\ntrap 'rm -f \"$f\"' EXIT\ncat >\"$f\" || exit 1\n{CURL}-X PUT -H 'Content-Type: application/json' --data-binary @\"$f\" \"http://127.0.0.1:$port{p}\"");
            run(url, password, &cmd, body.as_bytes(), 16, API).and_then(controller_body)
        }
        _ => Err("Функция требует расширенного адаптера"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_proxy_commands() {
        assert!(!snapshot().contains("REMOTE_ADDR"));
        assert!(send("", "", "PUT", "/proxies/a;bad", "").is_err());
    }
    #[test]
    fn curl_status_is_required_even_for_empty_responses() {
        assert!(CURL.contains("-w '%{http_code}'"));
        assert_eq!(controller_body(b"{}200".to_vec()).unwrap(), b"{}");
        assert!(controller_body(b"204".to_vec()).unwrap().is_empty());
        for body in ["", "20", "2xx", "{}", "302", "redirect307", "401", "500"] {
            assert_eq!(controller_body(body.as_bytes().to_vec()), Err(API));
        }
    }
}
