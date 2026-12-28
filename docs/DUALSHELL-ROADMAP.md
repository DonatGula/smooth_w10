# Smooth DualShell Roadmap

**Working name:** Smooth DualShell by NatGul  
**Repository:** `DonatGula/smooth_w10`  
**Supported targets planned:** Windows 10 22H2 build 19045 and Windows 11 x64  
**Current phase:** Phase 0 — source audit

## Principles

1. Keep upstream architecture and preserve upstream attribution and GPL-3.0-only obligations.
2. Keep `main` as a stable baseline; integrate work through feature branches and reviewed pull requests.
3. Prefer runtime capability detection over scattered OS-version checks.
4. Preserve the motion engine and native compositor rendering wherever supported.
5. Never leave the user without a working Windows taskbar or keyboard.
6. Degrade optional features gracefully instead of crashing or blocking startup.
7. Do not claim Windows 10 support until tested on a real Windows 10 22H2 system.

## Phases

### Phase 0 — Audit (current)
- [x] Confirm repository baseline and license.
- [x] Review workspace structure, CI and current glass fallback.
- [x] Identify high-risk Windows shell integration areas.
- [x] Document API matrix, risks and acceptance criteria.
- [ ] Review every platform module for version-sensitive APIs.
- [ ] Establish Windows 10 19045 test machine or runner.

**Exit condition:** source-level compatibility map and reproducible test plan.

### Phase 1 — Compatibility foundation
- [ ] Add `crates/platform/src/compatibility/`.
- [ ] Add OS version/build information with unit-testable parsing.
- [ ] Add capability model for backdrop, taskbar, keyboard, DPI and optional integrations.
- [ ] Ensure capability probing cannot crash startup.
- [ ] Add unit tests for version parsing and fallback selection.

**Exit condition:** compatibility module builds and tests on the existing CI baseline; no behavior change unless a capability is explicitly selected.

### Phase 2 — Visual engine
- [ ] Select live backdrop only when the runtime supports it.
- [ ] Route Windows 10 to wallpaper backdrop when available.
- [ ] Retain solid fallback for missing wallpaper or rendering failure.
- [ ] Validate composition device loss, multiple monitors and mixed DPI.
- [ ] Preserve spring/motion behavior and reduced-motion settings.

**Exit condition:** all backdrop modes are deterministic and graceful on both OS targets.

### Phase 3 — Shell integration
- [ ] Validate taskbar hide/show and appbar reservation on Windows 10.
- [ ] Validate guard recovery, `--restore`, Explorer restart and forced termination.
- [ ] Validate keyboard hook and shortcut handoff.
- [ ] Validate Start/search/Alt+Tab focus behavior.
- [ ] Validate notification-area icons and context menus.
- [ ] Gate any feature that fails Windows 10 testing; keep native Windows behavior available.

**Exit condition:** no shell lockout or taskbar-loss scenario in the acceptance checklist.

### Phase 4 — Feature parity
- [ ] Clipboard and screenshot workflows.
- [ ] Notifications and login-code handling.
- [ ] Audio, per-app volume and media sessions.
- [ ] Wi-Fi, Bluetooth, brightness and power controls.
- [ ] Calendar, weather and optional network-backed features.
- [ ] Document features that cannot be made equivalent on Windows 10.

**Exit condition:** every feature is either tested, safely disabled, or handed back to Windows.

### Phase 5 — QA, performance and release
- [ ] CI formatting, Clippy and unit tests pass.
- [ ] Build release artifact for x64.
- [ ] Run Windows 10 19045 manual acceptance suite.
- [ ] Run Windows 11 regression suite.
- [ ] Measure idle CPU, private memory, startup time and animation smoothness on documented hardware.
- [ ] Verify install, update, rollback, uninstall and recovery.
- [ ] Update README support statement only after test evidence exists.
- [ ] Publish checksums and build provenance.

**Exit condition:** signed-off test report and release notes with known limitations.

## Initial acceptance checklist

- [ ] First launch uses `--try`; native taskbar remains visible.
- [ ] App can quit without leaving shell state changed.
- [ ] `--restore` works after a simulated interrupted session.
- [ ] Guard restores taskbar after process crash.
- [ ] Guard restores taskbar after process-tree termination.
- [ ] Explorer restart does not strand the app or hide the new taskbar incorrectly.
- [ ] Keyboard modifiers are never left logically pressed.
- [ ] Start and Alt+Tab can be handed back to Windows.
- [ ] Wallpaper and solid backdrop fallbacks work.
- [ ] Mixed-DPI monitor layout is correct.
- [ ] Sleep/resume and display hot-plug are stable.
- [ ] Install and uninstall leave no unwanted startup entry or shell residue.

## Performance targets

These are goals, not measured results or guarantees:

- Idle CPU: below 1% of one logical core in a quiet desktop state.
- Memory: aim for a lightweight footprint comparable to upstream; measure private bytes and working set separately.
- Animation: no avoidable CPU-driven frame loop; preserve compositor-driven motion.
- Startup: no blocking optional capability probe on the UI thread.

Performance must be measured on both operating systems before release claims are made.
