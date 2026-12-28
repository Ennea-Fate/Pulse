# Read server and service health

[Pulse](../../README.md) · [Русский](../ru/health.md)

| Reading | What it measures |
| --- | --- |
| TCP | Time from this PC to establish a connection to a node port. A successful handshake cannot confirm VPN access. |
| HTTPS | Delay reported by Mihomo for its configured check. F5 reads history. Configure periodic tests in Mihomo and verify the test URL. Samples older than 390 seconds are stale by default. |
| Stability | Successful checks among up to 20 recent samples, or a supplied stability report where available. Check the sample count before comparing nodes. |

Direct TCP can reveal your network's public address. With [SSH](ssh.md), review temporary firewall access first. CGI v2 requires `tcp_enabled`, inline `targets` or an absolute `targets_file` pointing to a JSON object with a `targets` field mapping exact node names to permitted public IPv4 and port pairs, and client opt-in. The network must provide the direct route.

## Compare routes

In **F1 → Services** choose up to 12 services. Use a domain such as `example.org` without a scheme. For CGI v2, allow that exact domain in `sites`, set `direct_interface` and `site_proxy_port`, and run `/usr/lib/pulse/refresh` for scheduled results. SSH can discover a local SOCKS listener on `127.0.0.1` named with a `-site` suffix. Verify that the listener uses the intended group.

A manual comparison sends HTTPS HEAD requests through the selected interface and local proxy to the same resolved IPv4. A 2xx or 3xx result indicates reachability. Redirects are not followed. Confirm actual routing separately, especially under transparent interception. [Check details](../../CHECKS.md)
