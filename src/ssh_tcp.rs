//! LAN TCP probes for OpenClash. Discovery and consent are separate operations.
use crate::{adapter, mihomo, ssh};
use serde_json::Value;

type Result<T> = std::result::Result<T, &'static str>;
const INVALID: &str = "Неверные адреса TCP";
const NO_RULE: &str = "Нет доступа к прямым замерам TCP";

fn collector(group: &str) -> Result<String> {
    if group.is_empty() || group.len() > 1024 || group.chars().any(char::is_control) {
        return Err("Некорректная группа");
    }
    let quoted = group.replace('\'', "'\\''");
    Ok(format!(
        r#"set -eu
export PULSE_GROUP='{quoted}'
src=$(uci -q get openclash.config.config_path)
[ -n "$src" ]
export PULSE_PROFILE="/etc/openclash/$(basename "$src")"
[ -f "$PULSE_PROFILE" ] || export PULSE_PROFILE="$src"
exec timeout 16 lua -"#
    ))
}

const LUA: &str = concat!(
    "package.preload['checks']=function()\n",
    include_str!("../openwrt/checks.lua"),
    "\nend\npackage.preload['targets']=function()\n",
    include_str!("../openwrt/targets.lua"),
    "\nend\nio.write(require('luci.jsonc').stringify(require('targets').collect()))\n"
);

// Install both rules atomically. Eight batches of three seconds fit the window.
// The kernel expires every element independently of the detached cleanup.
const WINDOW: &str = r#"set -eu
peer=$(printf '%s\n' "$SSH_CONNECTION" | awk 'NF==4 {print $1}')
printf '%s\n' "$peer" | grep -Eq '^([0-9]{1,3}\.){3}[0-9]{1,3}$'
# Consult only the configured logical LAN. Never guess from the peer route.
if command -v ubus >/dev/null && command -v jsonfilter >/dev/null; then
    lan=$(ubus call network.interface.lan status | jsonfilter -e '@.l3_device')
else
    lan=$(uci -q get network.lan.device)
fi
case "$lan" in ''|lo|[!a-zA-Z0-9_]*|*[!a-zA-Z0-9._-]*) exit 1;; esac
[ "${#lan}" -le 15 ] && [ -d "/sys/class/net/$lan" ] || exit 1
for chain in openclash forward_lan accept_to_wan; do
    nft list chain inet fw4 "$chain" >/dev/null
done
mac=$(ip -4 neigh show dev "$lan" | awk -v host="$peer" '$1==host && !/FAILED|INCOMPLETE/ {for(i=2;i<NF;i++) if($i=="lladdr") print $(i+1)}')
[ "$(printf %s "$mac" | wc -c)" -eq 17 ]
printf '%s\n' "$mac" | grep -Eq '^[0-9a-fA-F][02468aAcCeE](:[0-9a-fA-F]{2}){5}$'
[ "$mac" != "00:00:00:00:00:00" ]
id=$(cut -c1-8 /proc/sys/kernel/random/uuid)
printf '%s\n' "$id" | grep -Eq '^[0-9a-f]{8}$'
tag="pulse_tcp_$id"
command -v setsid >/dev/null
nft -f - <<RULES
create set inet fw4 $tag { type ipv4_addr . inet_service; flags timeout; timeout 25s; }
add element inet fw4 $tag { __PAIRS__ }
insert rule inet fw4 openclash iifname "$lan" ether saddr $mac ip saddr $peer ip ttl 59 ip daddr . tcp dport @$tag counter return comment "$tag"
insert rule inet fw4 forward_lan iifname "$lan" ether saddr $mac ip saddr $peer ip ttl 58 ip daddr . tcp dport @$tag counter jump accept_to_wan comment "$tag"
RULES
setsid sh -s "$tag" >/dev/null 2>&1 <<'CLEAN' &
sleep 26
for c in openclash forward_lan; do
    nft -a list chain inet fw4 "$c" | awk -v target="\"$1\"" '/# handle / { for(i=1;i<NF;i++) if($i=="comment" && $(i+1)==target) print $NF }' | while read -r h;do
        nft delete rule inet fw4 "$c" handle "$h" || :
    done
done
nft delete set inet fw4 "$1" || :
CLEAN
echo READY
"#;

fn prepare(
    mut doc: Value,
    proxies: &Value,
    group: &str,
    permit: bool,
) -> Result<(Vec<u8>, Option<String>)> {
    let members = proxies["proxies"][group]["all"]
        .as_array()
        .ok_or("Группа VPN не найдена")?;
    let targets = doc["targets"].as_object_mut().ok_or(INVALID)?;
    if targets.len() > 64 {
        return Err(INVALID);
    }
    targets.retain(|name, _| {
        members.iter().any(|m| m.as_str() == Some(name.as_str()))
            && proxies["proxies"][name].is_object()
            && proxies["proxies"][name].get("all").is_none()
            && !matches!(name.as_str(), "DIRECT" | "REJECT" | "GLOBAL")
    });
    let names = targets.keys().cloned().collect::<Vec<_>>();
    let allowed = adapter::addresses(&doc, &names)?;
    if allowed.values().map(Vec::len).sum::<usize>() != names.len() {
        return Err(INVALID);
    }
    let script = permit.then(|| {
        let mut pairs = allowed
            .keys()
            .map(|addr| format!("{} . {}", addr.ip(), addr.port()))
            .collect::<Vec<_>>();
        pairs.sort_unstable();
        WINDOW.replace("__PAIRS__", &pairs.join(", "))
    });
    Ok((serde_json::to_vec(&doc).map_err(|_| INVALID)?, script))
}

/// Pass permit=true only from the scheduled measurement after explicit consent.
/// The settings probe passes false and never changes the firewall.
pub fn targets(url: &str, key: &str, group: &str, permit: bool) -> Result<Vec<u8>> {
    if !crate::endpoint::is_ssh(url) {
        return Err(INVALID);
    }
    let bytes = ssh::exec(url, key, &collector(group)?, LUA.as_bytes(), 19)?;
    let doc = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    let proxies = mihomo::proxies(url, key)?;
    let (body, script) = prepare(doc, &proxies, group, permit)?;
    if crate::lifecycle::stopping() {
        return Err(NO_RULE);
    }
    if let Some(script) = script {
        let response = ssh::exec(url, key, "sh -s", script.as_bytes(), 6).map_err(|_| NO_RULE)?;
        if response != b"READY\n" {
            return Err(NO_RULE);
        }
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn restrict_to_current_nodes_and_deduplicate() {
        let ip = [1u8; 4].map(|n| n.to_string()).join(".");
        let doc =
            json!({"targets":{"a":[ip,443],"b":[ip,443],"foreign":[ip,80],"nested":[ip,8080]}});
        let p = json!({"proxies":{"pool":{"all":["a","b","nested"]},"a":{},"b":{},"foreign":{},"nested":{"all":["a"]}}});
        let (body, none) = prepare(doc.clone(), &p, "pool", false).unwrap();
        assert!(none.is_none());
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["targets"].as_object().unwrap().len(), 2);
        let (_, script) = prepare(doc, &p, "pool", true).unwrap();
        let s = script.unwrap();
        assert_eq!(s.matches(" . 443").count(), 1);
        assert!(!s.contains(" . 80"));
        assert_eq!(s.matches("ether saddr $mac ip saddr $peer").count(), 2);
        assert!(s.contains("timeout 25s"));
        assert_eq!(s.matches(r#"iifname "$lan""#).count(), 2);
        assert!(s.contains("network.interface.lan status"));
        assert!(!s.contains("br-lan"));
    }
    #[test]
    fn reject_invalid_inputs() {
        let p = json!({"proxies":{"pool":{"all":["n"]},"n":{}}});
        for ip in ["127.0.0.1", "host.example", "10; exit 0"] {
            assert!(prepare(json!({"targets":{"n":[ip,443]}}), &p, "pool", true).is_err());
        }
        assert!(collector("a\nb").is_err());
        assert!(collector("a'b").unwrap().contains("PULSE_GROUP='a'\\''b'"));
    }
}
