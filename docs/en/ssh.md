# OpenClash over built-in SSH

[Pulse](../../README.md) · [Русский](../ru/ssh.md)

Use a trusted OpenWrt LAN with password login as root on port 22, a compatible host key such as Ed25519, OpenClash with local Mihomo, UCI, curl, Lua, `luci.jsonc` and `nixio.fs`. If your policy forbids root passwords, use the [API](mihomo.md). Pulse sends collection code to Lua over SSH without installing a persistent agent.

OpenClash must expose the controller secret in UCI `openclash.config.dashboard_password`. A missing entry stops the request. The controller port comes from `openclash.config.cn_port` and defaults to 9090.

1. Obtain the router's SHA-256 host fingerprint independently, for example from its administrator via a trusted channel.
2. In Pulse enter the private IPv4 alone, such as `192.168.X.Y` (replace X and Y with numbers), and the root password. Select **Connect**. Confirm only an exact fingerprint match. Stop on any unexpected change.
3. Choose the monitored group. Under **OpenWrt**, verify interface names and leave TCP and backup sync off initially. Check and save. Look for uptime and traffic in the tray panel.

**Root remains privileged in read-only mode.** Optional TCP checks temporarily permit matching traffic from the verified LAN client IP and MAC to selected server addresses and ports for 25 seconds. The rule also matches other processes with the same packet characteristics. This requires compatible fw4/OpenClash chains, nft, ip, setsid, Ruby with YAML and a local server profile. See [advanced telemetry](telemetry.md) before enabling archive sync.
