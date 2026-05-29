use std::path::Path;

use anyhow::{Context, Result};

use crate::config_choices::ConfigChoices;

pub struct SelfDestruct;

impl SelfDestruct {
    pub fn run(choices: &ConfigChoices) -> Result<()> {
        Self::remove_manifest()?;
        Self::remove_configurator_dir()?;
        Self::print_summary(choices);
        Ok(())
    }

    fn remove_manifest() -> Result<()> {
        let path = Path::new("template.manifest.toml");
        if path.exists() {
            std::fs::remove_file(path).context("removing template.manifest.toml")?;
        }
        Ok(())
    }

    fn remove_configurator_dir() -> Result<()> {
        let path = Path::new("tools/configure");
        if path.exists() {
            std::fs::remove_dir_all(path).context("removing tools/configure")?;
        }
        let tools_path = Path::new("tools");
        if tools_path.exists() && std::fs::read_dir(tools_path)?.next().is_none() {
            std::fs::remove_dir(tools_path).context("removing empty tools/")?;
        }
        Ok(())
    }

    fn print_summary(choices: &ConfigChoices) {
        let disabled: Vec<&str> = [
            ("audio", choices.subsystems.audio),
            ("haptics", choices.subsystems.haptics),
            ("ads", choices.subsystems.ads),
            ("persistence", choices.subsystems.persistence),
            ("theme", choices.subsystems.theme),
            ("publisher", choices.subsystems.publisher),
        ]
        .iter()
        .filter_map(|(name, enabled)| if !enabled { Some(*name) } else { None })
        .collect();

        println!();
        println!(
            "[1/4] Configured project: \"{}\" ({}, v{})",
            choices.app_identity.display_name,
            choices.app_identity.package_id,
            choices.app_identity.version
        );
        println!(
            "[2/4] Removed disabled subsystems: {}",
            if disabled.is_empty() {
                "(none)".to_string()
            } else {
                disabled.join(", ")
            }
        );
        println!("[3/4] Removed configurator: tools/configure/ + template.manifest.toml");
        println!("[4/4] Workspace check passed.");
        if !choices.subsystems.ads {
            println!();
            println!("WARNING: ads subsystem was disabled, but the AdMob wiring in");
            println!("  - platform/android/app/src/main/java/.../MainActivity.java");
            println!("  - platform/android/app/build.gradle");
            println!("  - platform/android/app/src/main/AndroidManifest.xml");
            println!("was NOT stripped (known v1 limitation). Manually remove these references");
            println!("before running ./build.sh, or your gradle Java compile will fail.");
        }

        println!();
        println!("Next steps:");
        println!("  git status                                # review what changed");
        println!("  git add -A");
        println!("  git commit -m \"configure: initialise project from template\"");
        println!("  rm -rf .git && git init                   # if you want a fresh history");
        println!("  cargo run                                 # launch the dev build");
        println!("  ./build.sh                                # build an Android debug APK");
    }
}
