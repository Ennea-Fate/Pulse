# Switch VPN nodes

[Pulse](../../README.md) · [Русский](../ru/vpn.md)

Pulse changes a Mihomo selection. Routing rules determine who follows it. Confirm the impact with other users before switching a shared network.

1. Open **F1** and edit the connection. Note the original selection so you can restore it.
2. Choose a control group of type `Selector` and allow server changes. Save, expand the node list and select a node. Confirm the first change of the session.
3. Check the active selection in Mihomo. Select **Auto** to return control to the monitored group when available.

**Example** — monitor an automatic group named `Pool` containing `North` and `West`. A separate selector must offer all three choices, `Pool`, `North` and `West`. Auto selects `Pool`. Mihomo determines its algorithm. Monitoring a selector that controls itself permits manual choice only.

Returning to read-only prevents further changes from Pulse. Restore the original selection first if needed.

[Check node health](health.md)
