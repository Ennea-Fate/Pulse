# Install and update on Windows

[Pulse](../../README.md) · [Русский](../ru/installation.md)

Choose one Windows x64 package. The OpenWrt ZIP contains optional router scripts.

- **Installer** — run `Pulse-1.0.5-Setup.exe` under your own Windows account. Launch Pulse from the shortcut.
- **Portable** — extract all of `Pulse-1.0.5-win64.zip` to a writable folder and run `Pulse.exe`. The [profile and history](security.md) stay with your Windows account.

Before opening a download, compare the output below with its entry in `SHA256SUMS.txt` from a trusted source. Stop on a mismatch. A matching checksum alone cannot identify the publisher.

In your download folder, run the line matching your file.

```powershell
Get-FileHash .\Pulse-1.0.5-Setup.exe -Algorithm SHA256
Get-FileHash .\Pulse-1.0.5-win64.zip -Algorithm SHA256
```

## Upgrade or remove

For an installed copy, place the newer setup and matching `Pulse-update.json` together. Right-click the tray icon, select the update command, open the JSON and check the version and path. Pulse exits to start setup. Reopen Pulse yourself if you cancel.

For portable upgrades, exit from the tray, extract the new ZIP into a separate directory and launch the new copy. Keep the old directory until you verify your connection. Neither method updates the router.

Disable startup before uninstalling or deleting the portable folder. Local data survives removal.

[Connect for the first time](quick-start.md)

Use a dedicated folder. Portable setup updates preserve existing documents, which may then be out of date.
