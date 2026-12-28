# Advanced telemetry

[Pulse](../../README.md) · [Русский](../ru/telemetry.md)

Start with [OpenWrt](openwrt.md). CPU, available memory, storage, uptime and traffic come from the router. Temperature needs a sensor. In **F1 → Monitoring**, memory thresholds refer to free MiB and storage thresholds to percent used.

## Connect a report

SSH and CGI v2 can read existing router reports. For example, if a local service already writes `{"failopen":"normal"}` to the file below, merge these fields into `/etc/pulse-monitor.json`.

```json
{"version":2,"failopen_file":"/var/run/pulse/status.json"}
```

Check the producer's timestamp and compare the panel with its actual state. A static example cannot indicate live protection. Fail-Open may allow direct traffic when the VPN fails. Your router policy performs the switch. Pulse reports it. Subscription status, backup dates, router events and custom stability reports also require producers. See the [JSON examples](../../TELEMETRY.md).

## Optional SSH backup sync

Only enable this for an existing compatible encrypted CMS archive collection. Keep the recovery key separately. Pulse checks the latest seven archives every ten minutes after success, retries after two minutes on failure and retains up to ten local copies. It acknowledges the latest verified copy on the router, so other PCs may see that acknowledgment. Verify local recovery independently.
