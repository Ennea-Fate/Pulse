# Add OpenWrt metrics

[Pulse](../../README.md) · [Русский](../ru/openwrt.md)

For OpenClash routers with trusted root access, start with [built-in SSH](ssh.md). For an existing [Mihomo API](mihomo.md) connection, an administrator can instead provide a CGI adapter. Back up existing files before installation. Keep CGI on a trusted LAN.

## Basic CGI

1. Confirm CGI support, Lua 5.1 at `/usr/bin/lua`, `luci.jsonc` and `nixio.fs`. Copy `openwrt/pulse-monitor` from the OpenWrt ZIP to `/www/cgi-bin/pulse-monitor` with LF line endings and mode 755.
2. Generate a separate key with `openssl rand -hex 32`. Save the single line in `/etc/pulse-monitor.key` with mode 600, readable by the CGI account. Keep it outside the web root.
3. After connecting to Mihomo, select **+ OpenWrt**. Enter the base URL, e.g. `https://router.example.org`, with a trusted certificate and the adapter key. Omit the CGI path.
4. Choose different WAN and LAN devices from `/sys/class/net`. Select **Check**, then **Save**. Allow two polls for traffic rates. Confirm interface choices on multi-WAN systems.

## Optional CGI v2

Copy `gateway.lua`, `checks.lua`, `telemetry.lua` (644) and `refresh` (755) to `/usr/lib/pulse/` as root. Start with `{"version":2}` in `/etc/pulse-monitor.json` (600). Review `openwrt/example.json` before enabling [checks](health.md) or [reports](telemetry.md). To roll back, remove your refresh schedule and restore previous adapter files and settings.

[Detailed installation reference in Russian](../../OPENWRT.md)

Verify the CGI account can read the v2 configuration with mode 600. Check ownership if CGI runs as a separate user. Keep the file private.
