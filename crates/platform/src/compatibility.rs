//! Runtime capability policy shared by Windows-specific platform code.
//!
//! Keep OS-version checks and API probes out of UI code. Callers should probe the
//! API they intend to use, then ask this module for a safe fallback. A successful
//! OS-version check alone is never proof that a composition API is usable.

/// Windows version information supplied by the platform version probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OsVersion {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
}

impl OsVersion {
    /// Windows 10 client, including 22H2 (19045).
    pub const fn is_windows_10_or_later(self) -> bool {
        self.major > 10 || (self.major == 10 && self.build >= 10_240)
    }

    /// Windows 11 client builds begin at 22000.
    pub const fn is_windows_11_or_later(self) -> bool {
        self.major > 10 || (self.major == 10 && self.build >= 22_000)
    }

    /// The supported Windows 10 baseline for this fork.
    pub const fn meets_windows_10_baseline(self) -> bool {
        self.major == 10 && self.build >= 19_045
            || self.major > 10
    }
}

/// Backdrop choice after runtime API probes have completed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackdropMode {
    Live,
    Wallpaper,
    Solid,
}

/// Inputs are runtime outcomes, not assumptions based only on the OS version.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BackdropProbe {
    pub host_backdrop_available: bool,
    pub wallpaper_available: bool,
}

/// Select the richest backdrop that was actually proven usable.
pub const fn select_backdrop(probe: BackdropProbe) -> BackdropMode {
    if probe.host_backdrop_available {
        BackdropMode::Live
    } else if probe.wallpaper_available {
        BackdropMode::Wallpaper
    } else {
        BackdropMode::Solid
    }
}

/// Result of evaluating the minimum supported OS policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportStatus {
    Supported,
    Unsupported,
}

/// Evaluate the documented minimum OS. This does not replace runtime API probes.
pub const fn support_status(version: OsVersion) -> SupportStatus {
    if version.meets_windows_10_baseline() {
        SupportStatus::Supported
    } else {
        SupportStatus::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_10_22h2_is_supported() {
        let version = OsVersion { major: 10, minor: 0, build: 19_045 };
        assert_eq!(support_status(version), SupportStatus::Supported);
        assert!(!version.is_windows_11_or_later());
    }

    #[test]
    fn windows_11_build_is_supported() {
        let version = OsVersion { major: 10, minor: 0, build: 22_000 };
        assert_eq!(support_status(version), SupportStatus::Supported);
        assert!(version.is_windows_11_or_later());
    }

    #[test]
    fn older_windows_10_build_is_below_project_baseline() {
        let version = OsVersion { major: 10, minor: 0, build: 18_362 };
        assert_eq!(support_status(version), SupportStatus::Unsupported);
    }

    #[test]
    fn backdrop_falls_back_from_live_to_wallpaper() {
        let probe = BackdropProbe {
            host_backdrop_available: false,
            wallpaper_available: true,
        };
        assert_eq!(select_backdrop(probe), BackdropMode::Wallpaper);
    }

    #[test]
    fn backdrop_falls_back_to_solid_when_no_probe_succeeds() {
        assert_eq!(select_backdrop(BackdropProbe::default()), BackdropMode::Solid);
    }

    #[test]
    fn live_backdrop_wins_only_when_probe_succeeds() {
        let probe = BackdropProbe {
            host_backdrop_available: true,
            wallpaper_available: true,
        };
        assert_eq!(select_backdrop(probe), BackdropMode::Live);
    }
}
