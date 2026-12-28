# Windows API Compatibility Matrix

This is an implementation and test-planning matrix for the Windows 10 22H2 (19045) target. It is deliberately conservative: a Rust binding existing in `windows` does not prove that an API is available on every supported Windows build or that the shell behavior is identical.

**Legend**
- **Existing**: source code already uses the relevant subsystem.
- **Fallback exists**: source contains a fallback path, but it still needs target-OS testing.
- **Audit required**: exact API availability and behavior must be verified before support is claimed.
- **Not yet certified**: no Windows 10 runtime test result is recorded in this repository.

| Subsystem | Source location | Current design / observation | Windows 10 plan | Status |
|---|---|---|---|---|
| Composition visuals | `crates/shell/src/surface.rs`, `crates/compose/src/glass.rs` | Uses Windows.UI.Composition visuals and compositor-driven animation | Keep shared renderer; probe optional composition features and provide graceful fallback | Audit required |
| Host backdrop | `crates/compose/src/glass.rs` | `CreateHostBackdropBrush()` attempted for live backdrop; failure currently falls back to solid | Runtime probe; use wallpaper-derived backdrop when live backdrop is unavailable | Fallback exists; not certified |
| Wallpaper backdrop | `crates/platform/src/wallpaper.rs`, `crates/compose/src/glass.rs` | Reads desktop wallpaper and can build image pixels | Preserve as Windows 10 glass fallback; handle slideshow, live wallpaper, missing image and access failure | Fallback exists; test required |
| Solid backdrop | `crates/compose/src/glass.rs` | Solid color brush path exists | Always retain as final rendering fallback | Existing |
| Direct2D / DirectWrite | `crates/compose/src/gfx.rs`, `crates/compose/src/painter.rs` | Native drawing pipeline | Verify device creation, device loss recovery and text rendering on 19045 | Audit required |
| Taskbar / appbar | `crates/platform/src/taskbar.rs` | Replaces/hides taskbar and reserves screen edge | Preserve guard and restore; validate Windows 10 Explorer/taskbar lifecycle | High risk; test required |
| Notification area | `crates/platform/src/tray.rs` | Hosts and forwards tray icons | Validate legacy and modern tray icon interactions and context menus | Audit required |
| Keyboard hook | `crates/platform/src/keys.rs` | Low-level keyboard hook and shortcut state machine | Verify modifier pairing, lock/UAC/game behavior and native handoff | High risk; test required |
| DPI awareness | `crates/shell/src/main.rs` | Requests per-monitor awareness V2 | Verify mixed-DPI geometry and fallback behavior if call fails | Existing; test required |
| Desktop wallpaper COM | `crates/platform/src/wallpaper.rs` | Uses `IDesktopWallpaper` | Verify COM initialization and wallpaper retrieval on 19045; retain color fallback | Existing; test required |
| Clipboard | `crates/platform/src/clipboard.rs`, `crates/shell/src/clips.rs` | Native clipboard integration | Test text, file, image, privacy and clipboard ownership behavior | Audit required |
| Notifications | `crates/platform/src/notify.rs` | Windows notification integration | Validate notification access and graceful behavior when unavailable | Audit required |
| Audio / media | `crates/platform/src/audio.rs`, `crates/platform/src/media.rs` | Per-app volume and media session integrations | Test endpoints, session changes, device unplug and unsupported sessions | Audit required |
| Networking / Wi-Fi | `crates/platform/src/net.rs` | Native network and Wi-Fi integration | Test adapters, WPA variants, disabled radios and permission failures | Audit required |
| Power / brightness | `crates/platform/src/power.rs` | Power and display brightness controls | Test desktop/laptop distinction, AC/battery and unsupported monitors | Audit required |
| Start / search / Alt+Tab | `crates/shell/src/*.rs` | Replaces selected shell entry points | Test focus, native handoff, elevated apps, games and Explorer restart | High risk; test required |
| Guard / restore | `crates/shell/src/guard.rs`, `crates/platform/src/taskbar.rs` | Separate recovery process and restore command | Must pass crash and forced termination tests before enabling replacement | Existing; critical test required |

## Runtime capability policy

The compatibility layer should report capabilities, not expose raw OS build checks to UI code. A capability should be enabled only after a safe probe or a reliable documented platform guarantee. If a probe fails, the caller must select a known fallback.

Recommended backdrop order:

1. Live host backdrop, only when the runtime probe and brush creation both succeed.
2. Wallpaper-derived backdrop, when the wallpaper can be read and rendered.
3. Solid color backdrop, always available as the final fallback.

Recommended integration policy:

- Keep the safe `--try` mode as the default validation path.
- Treat taskbar replacement and keyboard interception as separate feature gates during Windows 10 bring-up.
- Do not silently swallow a failure that could leave the user without a taskbar or keyboard.
- Record OS version/build and capability decisions in diagnostic logs without collecting personal data.
- Never infer support from compile-time bindings alone.

## Required test environments

- Windows 10 22H2 x64, build 19045, fully updated.
- Windows 11 x64 (current supported release) as regression baseline.
- One display and multiple displays.
- Mixed scaling (100%, 125%, 150% or 200%).
- Standard user and elevated applications.
- Explorer restart, lock/unlock, sleep/resume and graphics-driver reset.
