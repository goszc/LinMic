# Changelog

## Unreleased

- Add local RNNoise-derived speech filtering with Off, Natural and Strong modes. Include processing delay in the latency estimate and clear filter history on mute and reconnection.
- Adapt the playout buffer to bursts of late packets and report the active phone profile in diagnostics.
- Re-anchor audio playout after capture stalls without resetting replay protection. Release sessions when the handshake response fails.
- Keep microphone controls together in the desktop window and collapse inactive monitor controls. Add filter controls in all six languages.
- Create private runtime and configuration directories before the service starts, including after a new login.

## 0.5.0

- Redesigned desktop GTK4 and Android interfaces: minimalist dark theme by default, textured aurora backdrop, gradient cards, clearer typography and lightweight animations.
- Desktop: animated circular level orb with gradient arc, ticks, rotating highlights and glow; smoothly interpolated waveform bars; redesigned segmented tabs, stat tiles, dialogs and compact layout; mute button styled amber while muted and re-enabled to unmute.
- Android: animated LevelOrbView, gradient rounded waveform bars with smoothing, pulsing status dot, faded tab transitions, gradient cards/buttons, custom aurora backdrop and pill-shaped inputs; dark theme is now the default.
- Fixed the desktop mute button being disabled while muted; quick metrics remain visible while muted.
- Desktop daemon exits non-zero when the PipeWire stream is lost so the service manager restarts and reconnects; unit hardened with `Restart=always` and filesystem/syscall restrictions.
- Handle SIGTERM/SIGHUP cleanly and remove the private IPC socket on service stop.
- Fix a session-start race that could panic after a concurrent disconnect; return typed `PROFILE_UNSUPPORTED` and `SESSION_BUSY` errors instead of closing silently.
- Dependency refresh (rustls, rustls-webpki, serde_json, rustix and other locked crates); document remaining non-exploitable/unmaintained advisories in `cargo audit`; toolchain updated to 1.100.1.
- Local monitoring keeps the user's preference across mute and reconnect, pauses when disconnected and stops when the interface exits.
- Pairing dialog closes when pairing completes and safely replaces stale dialogs; forgotten device rows disappear immediately; gain writes are debounced.
- Android: clear stale pairing when the PC identity changes, show a clear message when another phone is connected, and derive the diagnostics version from the installed package.
- Private writes tolerate stale temporary files; control-connection logs include the peer IP and omit normal disconnects.
- CLI `linmic status` prints a human summary; `--json` keeps the JSON output.
- CI: updated action pins, added an isolated PipeWire integration/lifecycle/soak job and `tests/lifecycle/run.py`.
- Release 0.5.0 APK is signed with a new release identity; uninstall 0.3.0 (or older) once before installing.

## 0.3.0

- Desktop: redesigned Microphone, Connection and Diagnostics tabs, receive-gain presets and local headphone monitoring with independent volume. Monitoring starts disabled, stops on disconnect/GUI exit and never falls back to a different capture source. Six desktop languages updated.

- Redesigned native interface with Microphone, Connection and Health tabs, persistent connection action, gain presets, readable levels and light/dark themes in six languages.
- Separate capture, sender and desktop-receipt progress from connection status. Bounded automatic recovery detects stalled audio and probes all-zero capture once until signal returns.
- Detect Android framework microphone silencing without bypassing privacy controls.
- Default compatibility capture uses shared VoiceCommunication; fast capture remains selectable.
- Service-owned native sessions, immediate privacy mute, sticky authenticated-session restart and safe cleanup across service replacement.
- Private bounded diagnostic history, explicit report copy, battery settings shortcut and one-tap audio repair.
- Compatible with desktop 0.2.0. Physical Samsung screen-off behavior still requires validation on the affected handset.

## Android 0.2.1

- Keep CPU and supported background Wi-Fi locks owned by the microphone service across screen-off and reconnect intervals. Android 14+ Wi-Fi lock restrictions still apply.
- Retry temporary TLS/EOF transport failures while stopping on certificate, pairing and permission failures.
- Reload the authenticated saved identity after first pairing before reconnecting.
- Avoid closing the PC socket when an unrelated default-network callback fires; actual transport failure is detected by the existing timeout.
- Compatible with desktop 0.2.0; same APK signing identity, versionCode 3.

## 0.2.0

- Code-only desktop/Android pairing using shared SPAKE2, certificate-bound mutual confirmation and persistent identity pinning.
- Release-signed Android APK, backup exclusions and private release-key storage.
- Gain up to +24 dB, smoothed changes and envelope limiter on Android and desktop.
- Input labels based on Android device type/product name, duplicate disambiguation and hotplug updates.
- Native GTK interface, pairing-code dialog with expiration, tray and desktop-portal shortcuts.
- LAN-only control acceptance and audio bound to the authenticated TCP peer address.
- GPL-3.0-or-later licensing, build/package scripts, CI and security/contribution documentation.

## 0.1.0 (local prototype)

- Oboe capture, Opus, authenticated UDP, Linux daemon/CLI and persistent PipeWire source.
- Initial manual fingerprint pairing, basic GUI, metrics, jitter, PLC/FEC and drift correction.
