use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use inquire::{Confirm, MultiSelect, Text, validator::Validation};

use crate::config_choices::{
    AdMobChoices, AndroidCargoConfig, AppIdentity, BrandingChoices, ConfigChoices,
    SubsystemToggles,
};

pub struct Prompts;

impl Prompts {
    pub fn run() -> Result<ConfigChoices> {
        let app_identity = Self::prompt_app_identity()?;
        let admob = Self::prompt_admob()?;
        let mut subsystems = Self::prompt_subsystems()?;
        let branding = Self::prompt_branding()?;
        subsystems.publisher = branding.publisher_provided();
        let android_cargo_config = Self::prompt_android_cargo_config()?;

        Ok(ConfigChoices {
            app_identity,
            admob,
            subsystems,
            branding,
            android_cargo_config,
        })
    }

    fn prompt_app_identity() -> Result<AppIdentity> {
        let display_name = Text::new("App display name (shown in launcher)?")
            .with_help_message("e.g. My Cool App")
            .with_validator(|input: &str| {
                if input.trim().is_empty() {
                    Ok(Validation::Invalid("display name is required".into()))
                } else {
                    Ok(Validation::Valid)
                }
            })
            .prompt()
            .context("display name prompt failed")?;

        let package_id = Text::new("Android package ID (reverse DNS)?")
            .with_help_message("e.g. com.acme.coolapp — lowercase, at least one dot")
            .with_validator(Self::validate_package_id)
            .prompt()
            .context("package id prompt failed")?;

        let crate_name = Text::new("Cargo crate name (kebab-case)?")
            .with_help_message("e.g. my-cool-app — lowercase, hyphens allowed")
            .with_validator(Self::validate_crate_name)
            .prompt()
            .context("crate name prompt failed")?;

        let version = Text::new("Initial version?")
            .with_default("0.1.0")
            .with_validator(Self::validate_semver)
            .prompt()
            .context("version prompt failed")?;

        Ok(AppIdentity {
            display_name,
            package_id,
            crate_name,
            version,
        })
    }

    fn prompt_admob() -> Result<AdMobChoices> {
        let configure_admob = Confirm::new("Configure real AdMob unit IDs now?")
            .with_default(false)
            .with_help_message(
                "If no, falls back to Google's public test IDs (safe to ship for testing)",
            )
            .prompt()
            .context("admob confirm prompt failed")?;

        if !configure_admob {
            return Ok(AdMobChoices::default());
        }

        let application_id = Self::prompt_optional("AdMob application ID?")?;
        let banner_unit_id = Self::prompt_optional("AdMob banner unit ID?")?;
        let interstitial_unit_id = Self::prompt_optional("AdMob interstitial unit ID?")?;
        let rewarded_unit_id = Self::prompt_optional("AdMob rewarded unit ID?")?;

        let test_device_ids_raw = Text::new("Test device IDs (comma-separated, optional)?")
            .with_default("")
            .with_help_message(
                "AdMob policy: dev phones must be registered as test devices to view real ads",
            )
            .prompt()
            .context("test device ids prompt failed")?;

        let test_device_ids = if test_device_ids_raw.trim().is_empty() {
            Vec::new()
        } else {
            test_device_ids_raw
                .split(',')
                .map(|entry| entry.trim().to_string())
                .filter(|entry| !entry.is_empty())
                .collect()
        };

        Ok(AdMobChoices {
            application_id,
            banner_unit_id,
            interstitial_unit_id,
            rewarded_unit_id,
            test_device_ids,
        })
    }

    fn prompt_subsystems() -> Result<SubsystemToggles> {
        let all = vec!["audio", "haptics", "ads", "persistence", "theme"];
        let defaults = vec![0usize, 1, 2, 3, 4];
        let selected = MultiSelect::new(
            "Which subsystems do you want? (space to toggle, enter to confirm)",
            all,
        )
        .with_default(&defaults)
        .with_help_message("Deselected subsystems are stripped from the project")
        .prompt()
        .context("subsystem multiselect failed")?;

        Ok(SubsystemToggles {
            audio: selected.contains(&"audio"),
            haptics: selected.contains(&"haptics"),
            ads: selected.contains(&"ads"),
            persistence: selected.contains(&"persistence"),
            theme: selected.contains(&"theme"),
            publisher: false,
        })
    }

    fn prompt_branding() -> Result<BrandingChoices> {
        println!();
        println!("--- Branding ---");
        let publisher_svg_source = Self::prompt_optional_path(
            "Path to your publisher/brand SVG (blank to drop the publisher subsystem)?",
        )?;
        let launcher_framed_svg_source = Self::prompt_optional_path(
            "Path to your framed launcher icon SVG (blank to keep the generic placeholder)?",
        )?;
        let launcher_fullbleed_svg_source = Self::prompt_optional_path(
            "Path to your fullbleed launcher icon SVG (blank to keep the generic placeholder)?",
        )?;

        let regenerate_android_icons = if launcher_framed_svg_source.is_some()
            && launcher_fullbleed_svg_source.is_some()
        {
            let inkscape = Self::tool_available("inkscape");
            let convert = Self::tool_available("convert");
            if inkscape && convert {
                Confirm::new("Run scripts/generate-android-icons.sh now?")
                    .with_default(true)
                    .with_help_message(
                        "Regenerates every density bucket from the new launcher sources",
                    )
                    .prompt()
                    .context("icon regen confirm failed")?
            } else {
                println!(
                    "(skipping icon regen prompt: inkscape={}, convert={})",
                    inkscape, convert
                );
                false
            }
        } else {
            false
        };

        let regenerate_symlinks = Confirm::new(
            "Regenerate the Android assets symlink? (recommended on Windows)",
        )
        .with_default(true)
        .with_help_message(
            "Git on Windows often materializes platform/android/app/src/main/assets as a plain text file, breaking the Gradle build",
        )
        .prompt()
        .context("symlink regen confirm failed")?;

        Ok(BrandingChoices {
            publisher_svg_source,
            launcher_framed_svg_source,
            launcher_fullbleed_svg_source,
            regenerate_android_icons,
            regenerate_symlinks,
        })
    }

    fn prompt_android_cargo_config() -> Result<Option<AndroidCargoConfig>> {
        println!();
        println!("--- Android cross-compilation ---");

        let Some(host_tag_static) = AndroidCargoConfig::derive_host_tag() else {
            println!(
                "(unsupported host platform; .cargo/config.toml will not be generated — add it manually if needed)"
            );
            return Ok(None);
        };
        let host_tag = host_tag_static.to_string();

        let discovered = AndroidCargoConfig::find_ndk_root(&host_tag);
        let ndk_root = match &discovered {
            Some(path) => {
                println!("Discovered Android NDK at: {}", path.display());
                let accept = Confirm::new("Use this NDK root for .cargo/config.toml?")
                    .with_default(true)
                    .with_help_message(
                        "yes = use discovered path; no = enter a different path or skip",
                    )
                    .prompt()
                    .context("ndk discovery confirm failed")?;
                if accept {
                    Some(path.clone())
                } else {
                    Self::prompt_ndk_root_manual(&host_tag)?
                }
            }
            None => {
                println!(
                    "(no Android NDK auto-discovered; checked ANDROID_NDK_HOME, ANDROID_NDK_ROOT, NDK_HOME, ANDROID_NDK, and $ANDROID_HOME/ndk)"
                );
                Self::prompt_ndk_root_manual(&host_tag)?
            }
        };

        let Some(ndk_root) = ndk_root else {
            println!(
                "(skipping .cargo/config.toml — Android cross-compilation needs this; you can add it later)"
            );
            return Ok(None);
        };

        Ok(Some(AndroidCargoConfig {
            ndk_root,
            host_tag,
            android_api_level: 26,
        }))
    }

    fn prompt_ndk_root_manual(host_tag: &str) -> Result<Option<PathBuf>> {
        let host_tag_owned = host_tag.to_string();
        let raw = Text::new("NDK root path (blank to skip .cargo/config.toml generation)?")
            .with_default("")
            .with_help_message("e.g. /home/you/Android/Sdk/ndk/26.1.10909125")
            .with_validator(move |input: &str| {
                let trimmed = input.trim();
                if trimmed.is_empty() {
                    return Ok(Validation::Valid);
                }
                let path = Path::new(trimmed);
                if AndroidCargoConfig::validate_ndk_directory(path, &host_tag_owned) {
                    Ok(Validation::Valid)
                } else {
                    Ok(Validation::Invalid(
                        format!(
                            "NDK toolchain dir not found at {}/toolchains/llvm/prebuilt/{}/bin/",
                            trimmed, host_tag_owned
                        )
                        .into(),
                    ))
                }
            })
            .prompt()
            .context("ndk root prompt failed")?;
        let trimmed = raw.trim();
        Ok(if trimmed.is_empty() {
            None
        } else {
            Some(PathBuf::from(trimmed))
        })
    }

    fn prompt_optional_path(message: &str) -> Result<Option<PathBuf>> {
        let raw = Text::new(message)
            .with_default("")
            .with_validator(|input: &str| {
                let trimmed = input.trim();
                if trimmed.is_empty() {
                    return Ok(Validation::Valid);
                }
                if Path::new(trimmed).is_file() {
                    Ok(Validation::Valid)
                } else {
                    Ok(Validation::Invalid(
                        format!("no such file: {trimmed}").into(),
                    ))
                }
            })
            .prompt()
            .context("optional path prompt failed")?;
        let trimmed = raw.trim();
        Ok(if trimmed.is_empty() {
            None
        } else {
            Some(PathBuf::from(trimmed))
        })
    }

    fn tool_available(name: &str) -> bool {
        Command::new(name)
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    fn prompt_optional(message: &str) -> Result<Option<String>> {
        let raw = Text::new(message)
            .with_default("")
            .prompt()
            .context("optional prompt failed")?;
        Ok(if raw.trim().is_empty() {
            None
        } else {
            Some(raw)
        })
    }

    fn validate_package_id(
        input: &str,
    ) -> std::result::Result<Validation, Box<dyn std::error::Error + Send + Sync>> {
        let segments: Vec<&str> = input.split('.').collect();
        if segments.len() < 2 {
            return Ok(Validation::Invalid("must contain at least one dot".into()));
        }
        for segment in &segments {
            if segment.is_empty() {
                return Ok(Validation::Invalid("empty segment".into()));
            }
            let mut characters = segment.chars();
            let first = characters.next().unwrap();
            if !first.is_ascii_lowercase() {
                return Ok(Validation::Invalid(
                    "each segment must start with a lowercase letter".into(),
                ));
            }
            for character in characters {
                if !(character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || character == '_')
                {
                    return Ok(Validation::Invalid(
                        format!("invalid character `{character}` (allow a-z, 0-9, _)").into(),
                    ));
                }
            }
        }
        Ok(Validation::Valid)
    }

    fn validate_crate_name(
        input: &str,
    ) -> std::result::Result<Validation, Box<dyn std::error::Error + Send + Sync>> {
        if input.is_empty() {
            return Ok(Validation::Invalid("crate name is required".into()));
        }
        let mut characters = input.chars();
        let first = characters.next().unwrap();
        if !first.is_ascii_lowercase() {
            return Ok(Validation::Invalid(
                "must start with a lowercase letter".into(),
            ));
        }
        for character in characters {
            if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-') {
                return Ok(Validation::Invalid(
                    format!("invalid character `{character}` (allow a-z, 0-9, -)").into(),
                ));
            }
        }
        Ok(Validation::Valid)
    }

    fn validate_semver(
        input: &str,
    ) -> std::result::Result<Validation, Box<dyn std::error::Error + Send + Sync>> {
        let parts: Vec<&str> = input.split('.').collect();
        if parts.len() != 3 {
            return Ok(Validation::Invalid("must be MAJOR.MINOR.PATCH".into()));
        }
        for part in parts {
            if part.parse::<u32>().is_err() {
                return Ok(Validation::Invalid(
                    format!("segment `{part}` must be a non-negative integer").into(),
                ));
            }
        }
        Ok(Validation::Valid)
    }
}
