# Windows 10 / Windows 11 Runtime Test Plan

## Purpose

This checklist is the release gate for the Windows 10 compatibility fork. Passing compilation or running on a Windows Server hosted runner is not proof of compatibility with Windows 10 client 22H2.

## Required test machines

| Profile | Required OS | Purpose |
|---|---|---|
| W10-BASE | Windows 10 22H2, build 19045, x64 | Minimum supported client |
| W11-CURRENT | Supported Windows 11 x64 build | Regression comparison |

Record the exact edition, display version, OS build, GPU, GPU driver, display scaling, monitor count and whether the test account is elevated.

## 1. Build and automated tests

Run from a clean checkout on each test machine:

```powershell
rustup update stable
rustup default stable
rustup component add rustfmt clippy
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --keep-going
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
target\release\smooth.exe --version
```

Save the complete terminal output. A failed command blocks the test pass; do not skip it.

## 2. Launch, recovery and lifecycle

- [ ] First launch reaches the shell without an unhandled error.
- [ ] Second launch does not create a duplicate instance.
- [ ] Normal exit restores the original Windows taskbar and shell state.
- [ ] Use the documented restore command and confirm the original shell is restored.
- [ ] Use the documented try/recovery flow and confirm it does not strand the desktop.
- [ ] Restart Explorer and confirm Smooth recovers or exits safely.
- [ ] Test sign-out/sign-in and reboot.
- [ ] If safe in a disposable test account/VM, terminate the process and verify recovery; never perform destructive termination on a primary workstation.

## 3. Composition and visual fallback

- [ ] Live host backdrop works when the runtime probe and brush creation both succeed.
- [ ] When live backdrop creation fails, wallpaper fallback is selected.
- [ ] When wallpaper is unavailable or unreadable, solid fallback is selected.
- [ ] No blank, transparent, black-flashing or stale surfaces remain after switching modes.
- [ ] Verify blur, tint, shadows, rounded corners and animations while opening/closing panels.
- [ ] Repeat with transparency effects disabled and with a basic theme where applicable.

## 4. Taskbar and shell integration

- [ ] Taskbar appears in the expected location and remains interactive.
- [ ] Start menu, search and window switching remain accessible.
- [ ] Notification area, clock, network, audio and battery surfaces behave correctly.
- [ ] Clipboard, notifications and media controls remain functional.
- [ ] Explorer restart and display topology changes do not leave duplicate or missing taskbars.

## 5. Keyboard and input

- [ ] Test every documented Smooth shortcut.
- [ ] Modifier keys are released correctly when focus changes.
- [ ] Test with elevated and non-elevated applications.
- [ ] Test fullscreen applications and at least one game.
- [ ] Confirm shortcuts do not become stuck after sleep/resume or disconnecting a keyboard.

## 6. Display, power and performance

- [ ] Single monitor at 100% scaling.
- [ ] Multi-monitor with mixed scaling (for example 100% + 150%).
- [ ] Move windows between monitors and change primary display.
- [ ] Change resolution and scaling while Smooth is running.
- [ ] Lock/unlock, sleep/resume and fast user switching.
- [ ] Observe idle CPU/RAM and animation smoothness; record measurements rather than estimating them.

## 7. Results template

For every test run, record:

- OS edition / version / build:
- Architecture:
- CPU / RAM:
- GPU / driver:
- Display(s) / scaling:
- Git commit:
- Commands and exit codes:
- Passed checks:
- Failed checks and reproduction steps:
- Logs / screenshots:
- Overall result: PASS / FAIL / BLOCKED

## Release criteria

Windows 10 support may be declared only after the full build/test commands pass and all critical lifecycle, taskbar, keyboard, composition, display and power checks pass on a real Windows 10 22H2 build 19045 x64 machine. Hosted CI results are supplementary.
