use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ConfigChoices {
    pub app_identity: AppIdentity,
    pub admob: AdMobChoices,
    pub subsystems: SubsystemToggles,
    pub branding: BrandingChoices,
    pub android_cargo_config: Option<AndroidCargoConfig>,
}

#[derive(Debug, Clone)]
pub struct AppIdentity {
    pub display_name: String,
    pub package_id: String,
    pub crate_name: String,
    pub version: String,
}

#[derive(Debug, Clone, Default)]
pub struct AdMobChoices {
    pub application_id: Option<String>,
    pub banner_unit_id: Option<String>,
    pub interstitial_unit_id: Option<String>,
    pub rewarded_unit_id: Option<String>,
    pub test_device_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SubsystemToggles {
    pub audio: bool,
    pub haptics: bool,
    pub ads: bool,
    pub persistence: bool,
    pub theme: bool,
    pub publisher: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BrandingChoices {
    pub publisher_svg_source: Option<PathBuf>,
    pub launcher_framed_svg_source: Option<PathBuf>,
    pub launcher_fullbleed_svg_source: Option<PathBuf>,
    pub regenerate_android_icons: bool,
    pub regenerate_symlinks: bool,
}

impl BrandingChoices {
    pub fn publisher_provided(&self) -> bool {
        self.publisher_svg_source.is_some()
    }
}

#[derive(Debug, Clone)]
pub struct AndroidCargoConfig {
    pub ndk_root: PathBuf,
    pub host_tag: String,
    pub android_api_level: u32,
}

impl AndroidCargoConfig {
    pub fn derive_host_tag() -> Option<&'static str> {
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Some("linux-x86_64")
        } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
            Some("darwin-x86_64")
        } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Some("darwin-arm64")
        } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Some("windows-x86_64")
        } else {
            None
        }
    }

    pub fn find_ndk_root(host_tag: &str) -> Option<PathBuf> {
        const NDK_VARS: &[&str] = &[
            "ANDROID_NDK_HOME",
            "ANDROID_NDK_ROOT",
            "NDK_HOME",
            "ANDROID_NDK",
        ];
        for variable in NDK_VARS {
            let Ok(value) = std::env::var(variable) else {
                continue;
            };
            let trimmed = value.trim();
            if trimmed.is_empty() {
                continue;
            }
            let candidate = PathBuf::from(trimmed);
            if Self::validate_ndk_directory(&candidate, host_tag) {
                return Some(candidate);
            }
            eprintln!(
                "[configure] {variable} points to {} but toolchains/llvm/prebuilt/{host_tag}/bin/ \
                 is missing; trying next source",
                candidate.display()
            );
        }

        const SDK_VARS: &[&str] = &["ANDROID_HOME", "ANDROID_SDK_ROOT"];
        for variable in SDK_VARS {
            let Ok(value) = std::env::var(variable) else {
                continue;
            };
            let trimmed = value.trim();
            if trimmed.is_empty() {
                continue;
            }
            let ndk_directory = PathBuf::from(trimmed).join("ndk");
            let Ok(entries) = std::fs::read_dir(&ndk_directory) else {
                continue;
            };
            let mut versions: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect();
            versions.sort_by(|left, right| {
                Self::parse_version_segments(right).cmp(&Self::parse_version_segments(left))
            });
            for candidate in versions {
                if Self::validate_ndk_directory(&candidate, host_tag) {
                    return Some(candidate);
                }
            }
        }

        None
    }

    pub fn validate_ndk_directory(path: &Path, host_tag: &str) -> bool {
        path.join("toolchains")
            .join("llvm")
            .join("prebuilt")
            .join(host_tag)
            .join("bin")
            .is_dir()
    }

    fn parse_version_segments(path: &Path) -> Vec<u32> {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| {
                name.split('.')
                    .filter_map(|segment| segment.parse::<u32>().ok())
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl ConfigChoices {
    pub fn package_path(&self) -> String {
        self.app_identity.package_id.replace('.', "/")
    }

    pub fn crate_name_snake(&self) -> String {
        self.app_identity.crate_name.replace('-', "_")
    }

    pub fn crate_name_upper_snake(&self) -> String {
        self.crate_name_snake().to_uppercase()
    }
}
