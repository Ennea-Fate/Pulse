# Troubleshooting

[Pulse](../../README.md) · [Русский](../ru/troubleshooting.md)

| Symptom | First check |
| --- | --- |
| Window disappeared | Click the tray icon, including under hidden icons. Esc can hide the panel. |
| No groups | Verify the [controller address](mihomo.md), secret and nonempty groups. A 401 usually warrants checking credentials. |
| SSH fingerprint changed | Cancel. Verify identity and any key rotation with the administrator. See [security](security.md). |
| CGI returns 403 | Check the separate key and forwarding of `HTTP_AUTHORIZATION` and `HTTPS=on`. For 503, validate JSON and access to `/proc/uptime`. |
| Empty graphs | Wait two polls. Check the distinct WAN/LAN interfaces and their counters. |
| TCP works but HTTPS is stale | Check the controller test schedule and node history. [Compare measurements](health.md). |
| Only WAN checks appear | Check the dedicated listener and route settings. For CGI, verify the refresh job. |
| Auto unavailable | Check that the [control selector](vpn.md) includes the pool and every member. |

If the problem persists, record your Windows and Pulse versions, connection type, expected result and minimal steps. Use fictional names and remove all credentials and addresses before opening an issue.
