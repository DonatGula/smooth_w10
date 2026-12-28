# Windows 10 Compatibility Audit

**Project:** Smooth / `smooth_w10`  
**Audit baseline:** `main` at `f8599a83c7216d11eca02cb884f4af203839281f` (v0.6.0)  
**Target:** Windows 10 22H2 x64 (build 19045) and Windows 11 x64  
**Status:** Initial source review; not yet runtime-verified on Windows 10.

## Executive summary

The repository is a native Rust shell, not a web wrapper. Its workspace is split into `shell`, `platform`, `compose`, `core`, `motion`, and `shapes`. This separation is useful: Windows-specific capability checks and fallbacks should live in the platform layer, while the visual and motion models can remain shared.

The project is **not currently documented or validated as supporting Windows 10**. The README explicitly says Windows 11 is required. The 0.5.0 changelog does record a Windows 10 wallpaper image fallback for the glass backdrop, but that is one visual fallback, not proof that the full shell works on Windows 10.

No compatibility code has been changed in this audit commit. This document records the baseline and the work needed before enabling Windows 10 as a supported target.

## Repository baseline

- Workspace version: 0.6.0.
- Rust edition: 2021; minimum Rust version declared: 1.90.
- Windows bindings: `windows` / `windows-core` pinned to 0.62.2.
- License: GPL-3.0-only at workspace level. Keep the license and preserve required notices/source obligations.
- CI currently runs on `windows-latest`, with format, Clippy, tests and release build. It does not establish a Windows 10 runtime test.
- The latest commit on the baseline branch is the upstream v0.6.0 release commit.

## Findings

### 1. Visual composition and glass

Relevant code:
- `crates/compose/src/glass.rs`
- `crates/shell/src/surface.rs`
- `crates/platform/src/wallpaper.rs`

The composition layer defines three backdrop modes: `Live`, `Wallpaper`, and `Solid`. For `Live`, it attempts `CreateHostBackdropBrush()`; if that fails, the code uses a solid color brush. Wallpaper is a separate pre-rendered brush path. This is a good fallback foundation, but the current selection policy and Windows 10 behavior need an explicit capability decision rather than relying only on an API failure.

**Action:** centralize backdrop capability selection. Prefer live host backdrop only when the runtime supports it and it actually works; otherwise use wallpaper-derived glass, then solid. Keep the wallpaper path optional and robust when wallpaper access fails.

### 2. Windows API and runtime assumptions

Relevant code:
- `crates/shell/src/main.rs`
- `crates/shell/src/surface.rs`
- `crates/platform/src/*.rs`

The shell uses Windows Composition types directly in its rendering path. The platform crate contains Win32, COM, shell, audio, notification, networking, tray and taskbar integrations. This means a successful compile against the Windows SDK bindings is not enough: APIs can be present in the bindings while unavailable or behaviorally different on a target OS build.

**Action:** introduce a small compatibility/capabilities module in `smooth-platform`, use runtime checks for optional APIs, and audit feature groups independently. Avoid scattering build-number checks throughout UI code.

### 3. Taskbar replacement and recovery

Relevant code:
- `crates/platform/src/taskbar.rs`
- `crates/shell/src/guard.rs`
- `crates/shell/src/main.rs`

Taskbar replacement is a high-risk integration point. The existing recovery design and `--restore` path must remain intact. Windows 10 taskbar behavior, Explorer restart behavior, multi-monitor taskbars, auto-hide and notification-area icons need real-device testing.

**Action:** preserve the existing guard/restore design. Do not enable destructive taskbar replacement by default on Windows 10 until the recovery scenarios pass.

### 4. Keyboard, Start and shell integration

Relevant code:
- `crates/platform/src/keys.rs`
- `crates/shell/src/input.rs`
- `crates/shell/src/main.rs`

Low-level keyboard handling and replacing Start/Alt+Tab behavior are sensitive to Windows shell behavior, foreground focus, games and elevated applications. Compatibility must be checked on Windows 10 separately from Windows 11.

**Action:** test shortcut press/release pairing, lock/unlock, UAC/elevated windows, games/fullscreen, Explorer restarts and fallback-to-native behavior. Preserve `--try` as the safe first-run mode.

### 5. DPI, displays and rendering

The entry point requests per-monitor DPI awareness V2. The surface renderer creates composition visuals and handles screen-sized overlays. Windows 10 22H2 supports modern per-monitor DPI behavior, but mixed-DPI and display hot-plug scenarios still need validation.

**Action:** test one and multiple monitors, mixed scaling, display orientation changes, remote desktop, sleep/resume and graphics-driver reset.

### 6. Build and test coverage

The current CI workflow uses `windows-latest`; this is useful for build and unit tests but is not a Windows 10 compatibility matrix.

**Action:** retain the existing job and add a Windows 10 22H2 validation lane where a supported runner is available. If hosted runners cannot provide Windows 10, use a documented self-hosted Windows 10 runner or a manual release gate. Never label the target supported based only on compilation.

## Risk register

| Area | Risk | Required validation |
|---|---|---|
| Backdrop / blur | Live backdrop unavailable or inconsistent | Capability probe, wallpaper fallback, solid fallback |
| Taskbar | Explorer/taskbar may not restore correctly | Crash, forced termination, Explorer restart, `--restore` |
| Keyboard hook | Shortcut leakage or stuck modifier | Press/release tests, lock screen, UAC, games |
| Start / Alt+Tab | Focus or shell conflicts | Repeated launch/switch, elevated apps, fullscreen |
| Tray icons | Different shell behavior | Legacy and modern tray apps, context menus |
| DPI / monitors | Incorrect geometry or clipping | Mixed DPI, hot-plug, orientation, remote session |
| Notifications / media | Feature/API availability differences | Per-feature graceful degradation |
| Installer / startup | Startup or uninstall residue | Fresh install, upgrade, uninstall, rollback |

## Acceptance criteria for Windows 10

Windows 10 support is not complete until all of the following are true:

1. Release build and automated tests pass.
2. App starts in `--try` without hiding the Windows taskbar or capturing shell shortcuts.
3. Backdrop chooses a supported mode and always has a visible fallback.
4. Taskbar recovery succeeds after normal exit, crash, forced process-tree termination and Explorer restart.
5. Start, search, Alt+Tab and keyboard shortcuts pass the compatibility test checklist.
6. Multi-monitor and mixed-DPI scenarios pass.
7. Unsupported optional features fail gracefully and are clearly disabled or handed back to Windows.
8. Install, update, rollback and uninstall leave Windows shell state recoverable.
9. The README only claims Windows 10 support after the above has been tested on build 19045.

## Next implementation step

Add the runtime capability layer in `crates/platform/src/compatibility/` and route backdrop selection through it. Keep this first code change small and testable; do not rewrite taskbar or keyboard behavior in the same commit.
