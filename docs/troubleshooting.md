# Troubleshooting

- PC not found: keep both devices on the same private network; disable wireless client isolation or use USB tethering. Enter the PC IP manually if multicast discovery is blocked. Permit TCP 39820, UDP 39821 and UDP 5353 only from the local subnet. With ufw:
  ```sh
  for net in 192.168.0.0/16 10.0.0.0/8 172.16.0.0/12; do
    sudo ufw allow from "$net" to any port 39820 proto tcp comment 'LinMic control'
    sudo ufw allow from "$net" to any port 39821 proto udp comment 'LinMic audio'
    sudo ufw allow from "$net" to any port 5353 proto udp comment 'LinMic mDNS discovery'
  done
  ```
  On firewalld, add the same three ports to the active zone restricted to the local subnets. Check `sudo ufw status verbose` or `firewall-cmd --list-all`.
- Pairing fails: open a new desktop pairing window and type its six digits within 120 seconds. Five exchanges exhaust the window. If the desktop identity changed, the Android app clears its saved pairing and asks for a new code; never disable certificate verification.
- Another phone is connected: the daemon only accepts one streaming phone at a time. Disconnect the active phone or forget it under Paired devices before connecting another.
- Pairings lost after reinstalling: back up `~/.local/share/linmic` (TLS identity `server.der`/`server-key.der` and paired `devices.json`) with restricted permissions; without it every phone must be paired again.
- PipeWire restarted: `linmic.service` restarts automatically when the PipeWire stream is lost. When running `linmicd` manually, stop it and start it again after restarting PipeWire.
- No sound: grant microphone permission, check both mute controls and select LinMic in the receiving application. Inspect `linmic status --json`, `wpctl status` and `journalctl --user -u linmic.service`.
- Low volume: raise phone gain gradually, then receiver gain if needed. Both support up to +24 dB with a limiter. A distant microphone still captures more room noise; digital gain cannot recover information absent from the source.
- Dropouts: try Stable, improve Wi-Fi signal, or use USB tethering. Avoid Bluetooth for minimum latency. Check PipeWire quantum and packet-loss metrics.
- APK installation conflict: uninstall the original 0.1.0 debug APK once. The 0.5.0 APK uses a new release signing identity, so uninstall 0.2.x/0.3.0 once before installing 0.5.0; future updates should keep the 0.5.0 identity.
- Desktop does not start: install GTK4, PipeWire and Opus, or build from source for your distribution. Run `linmic-gui` in a terminal for diagnostics.
- Input name is generic: the app can only display names and routes exposed by Android. Connect the external microphone before selecting it; unplugging updates the list.
