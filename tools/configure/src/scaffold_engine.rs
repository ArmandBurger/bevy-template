use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use globset::{Glob, GlobSet, GlobSetBuilder};
use walkdir::WalkDir;

use crate::config_choices::{AndroidCargoConfig, ConfigChoices};
use crate::manifest::{Rewrite, Symlink, TemplateManifest};

pub struct ScaffoldEngine;

impl ScaffoldEngine {
    pub fn apply(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        Self::validate(choices, manifest)?;
        println!("[scaffold] validate: OK");
        Self::apply_subsystems(choices, manifest)?;
        println!("[scaffold] subsystems: OK");
        Self::strip_marker_lines(choices)?;
        println!("[scaffold] marker_lines: OK");
        Self::apply_branding(choices)?;
        println!("[scaffold] branding: OK");
        Self::apply_rewrites(choices, manifest)?;
        println!("[scaffold] rewrites: OK");
        Self::apply_bulk_rewrites(choices, manifest)?;
        println!("[scaffold] bulk_rewrites: OK");
        Self::apply_path_renames(choices, manifest)?;
        println!("[scaffold] path_renames: OK");
        Self::apply_generated_files(choices, manifest)?;
        println!("[scaffold] generated_files: OK");
        Self::apply_cargo_config(choices)?;
        println!("[scaffold] cargo_config: OK");
        Self::apply_symlinks(choices, manifest)?;
        println!("[scaffold] symlinks: OK");
        Self::run_cargo_check()?;
        Ok(())
    }

    fn validate(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        for rewrite in &manifest.rewrites {
            if !Path::new(&rewrite.file).exists() {
                bail!(
                    "manifest rewrite references missing file: {}",
                    rewrite.file
                );
            }
            Self::resolve_placeholder(&rewrite.replace_from, choices).with_context(|| {
                format!("rewrite for {} references unknown field", rewrite.file)
            })?;
        }

        for bulk in &manifest.bulk_rewrites {
            if bulk.find.is_empty() {
                bail!("bulk_rewrite has empty find token");
            }
            Self::resolve_placeholder(&bulk.replace_from, choices).with_context(|| {
                format!("bulk_rewrite glob {} references unknown field", bulk.glob)
            })?;
        }

        for rename in &manifest.path_renames {
            let expanded = Self::expand_placeholders(&rename.from, choices, manifest);
            if !Path::new(&expanded).exists() {
                bail!("manifest path_rename source missing: {}", expanded);
            }
        }

        for generated in &manifest.generated_files {
            let template_path = format!("tools/configure/{}", generated.template);
            if !Path::new(&template_path).exists() {
                bail!(
                    "manifest generated_files template missing: {}",
                    template_path
                );
            }
            Self::evaluate_when(&generated.when, choices)
                .ok_or_else(|| anyhow!("unknown when predicate: {}", generated.when))?;
        }

        for symlink in &manifest.symlinks {
            if let Some(parent) = Path::new(&symlink.link).parent() {
                if !parent.exists() {
                    bail!(
                        "manifest symlink parent missing: {} (for link {})",
                        parent.display(),
                        symlink.link
                    );
                }
            }
        }

        Ok(())
    }

    fn apply_subsystems(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        for subsystem in &manifest.subsystems {
            let enabled = Self::is_subsystem_enabled(&subsystem.name, choices);
            if enabled {
                continue;
            }

            for path_template in &subsystem.when_disabled_delete {
                let expanded = Self::expand_placeholders(path_template, choices, manifest);
                let path = Path::new(&expanded);
                if !path.exists() {
                    println!(
                        "[scaffold] subsystem {}: skipping missing {}",
                        subsystem.name, expanded
                    );
                    continue;
                }
                if path.is_dir() {
                    std::fs::remove_dir_all(path)
                        .with_context(|| format!("removing dir {expanded}"))?;
                } else {
                    std::fs::remove_file(path)
                        .with_context(|| format!("removing file {expanded}"))?;
                }
                println!(
                    "[scaffold] subsystem {}: deleted {}",
                    subsystem.name, expanded
                );
            }

            // Subsystem stripping runs before placeholder rewriting (see the
            // step order in `apply`), so Cargo.toml still holds the raw
            // `__APP_CRATE_NAME__-*` tokens at this point. Match those tokens
            // verbatim instead of expanding them to the final crate name —
            // expanding first would compare e.g. `mygame-audio` against a line
            // that still reads `__APP_CRATE_NAME__-audio`, silently match
            // nothing, and leave a dependency pointing at a just-deleted crate.
            if let Some(member) = &subsystem.when_disabled_strip_cargo_workspace_member {
                Self::strip_cargo_workspace_member("Cargo.toml", member)?;
            }
            if let Some(dep) = &subsystem.when_disabled_strip_cargo_workspace_dep {
                Self::strip_cargo_workspace_dep("Cargo.toml", dep)?;
            }
            if let Some(dep) = &subsystem.when_disabled_strip_root_dep {
                Self::strip_root_dep("Cargo.toml", dep)?;
            }
        }
        Ok(())
    }

    fn strip_marker_lines(choices: &ConfigChoices) -> Result<()> {
        let marker_prefix = "// MANIFEST: subsystem=";
        let exclude = Self::standard_exclude_globset()?;

        for entry in WalkDir::new(".")
            .into_iter()
            .filter_map(|item| item.ok())
            .filter(|item| item.file_type().is_file())
            .filter(|item| {
                item.path()
                    .extension()
                    .and_then(|extension| extension.to_str())
                    == Some("rs")
            })
        {
            let path = entry.path();
            let relative = match path.strip_prefix(".") {
                Ok(stripped) => stripped,
                Err(_) => path,
            };
            if exclude.is_match(relative) {
                continue;
            }

            let contents = std::fs::read_to_string(path)
                .with_context(|| format!("reading {}", path.display()))?;
            if !contents.contains(marker_prefix) {
                continue;
            }
            let kept: Vec<&str> = contents
                .lines()
                .filter(|line| {
                    let Some(position) = line.find(marker_prefix) else {
                        return true;
                    };
                    let after = &line[position + marker_prefix.len()..];
                    let subsystem_name: String = after
                        .chars()
                        .take_while(|character| {
                            character.is_ascii_alphanumeric() || *character == '_'
                        })
                        .collect();
                    Self::is_subsystem_enabled(&subsystem_name, choices)
                })
                .collect();
            let mut rewritten = kept.join("\n");
            if !rewritten.ends_with('\n') {
                rewritten.push('\n');
            }
            std::fs::write(path, rewritten)
                .with_context(|| format!("writing {}", path.display()))?;
        }
        Ok(())
    }

    fn apply_branding(choices: &ConfigChoices) -> Result<()> {
        let branding = &choices.branding;

        if let Some(source) = &branding.publisher_svg_source {
            let destination = Path::new("assets/branding/publisher.svg");
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("mkdir -p {}", parent.display()))?;
            }
            std::fs::copy(source, destination).with_context(|| {
                format!(
                    "copying publisher SVG {} -> {}",
                    source.display(),
                    destination.display()
                )
            })?;
            println!("[scaffold] branding: copied publisher SVG");
        }

        if let Some(source) = &branding.launcher_framed_svg_source {
            let destination = Path::new("assets/branding/launcher_framed.svg");
            std::fs::copy(source, destination).with_context(|| {
                format!(
                    "copying framed launcher SVG {} -> {}",
                    source.display(),
                    destination.display()
                )
            })?;
            println!("[scaffold] branding: copied framed launcher SVG");
        }

        if let Some(source) = &branding.launcher_fullbleed_svg_source {
            let destination = Path::new("assets/branding/launcher_fullbleed.svg");
            std::fs::copy(source, destination).with_context(|| {
                format!(
                    "copying fullbleed launcher SVG {} -> {}",
                    source.display(),
                    destination.display()
                )
            })?;
            println!("[scaffold] branding: copied fullbleed launcher SVG");
        }

        if branding.regenerate_android_icons {
            let status = std::process::Command::new("bash")
                .arg("scripts/generate-android-icons.sh")
                .status()
                .context("invoking scripts/generate-android-icons.sh")?;
            if !status.success() {
                bail!(
                    "scripts/generate-android-icons.sh exited with {:?}",
                    status.code()
                );
            }
            println!("[scaffold] branding: regenerated Android launcher icons");
        }

        Ok(())
    }

    fn apply_rewrites(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        let mut grouped: std::collections::HashMap<&String, Vec<&Rewrite>> =
            std::collections::HashMap::new();
        for rewrite in &manifest.rewrites {
            grouped.entry(&rewrite.file).or_default().push(rewrite);
        }

        for (file_path, rewrites) in grouped {
            let path = Path::new(file_path);
            if !path.exists() {
                println!("[scaffold] rewrites: skipping missing {file_path}");
                continue;
            }
            let mut contents = std::fs::read_to_string(path)
                .with_context(|| format!("reading {file_path}"))?;
            for rewrite in rewrites {
                let replacement = Self::resolve_placeholder(&rewrite.replace_from, choices)?;
                contents = contents.replace(&rewrite.find, &replacement);
            }
            std::fs::write(path, contents)
                .with_context(|| format!("writing {file_path}"))?;
            println!("[scaffold] rewrites: applied to {file_path}");
        }
        Ok(())
    }

    fn apply_bulk_rewrites(
        choices: &ConfigChoices,
        manifest: &TemplateManifest,
    ) -> Result<()> {
        for bulk in &manifest.bulk_rewrites {
            let include_glob = Glob::new(&bulk.glob)
                .with_context(|| format!("compiling glob {}", bulk.glob))?
                .compile_matcher();
            let exclude_set = Self::build_exclude_globset(&bulk.exclude)?;
            let replacement = Self::resolve_placeholder(&bulk.replace_from, choices)?;

            let mut count = 0usize;
            for entry in WalkDir::new(".")
                .into_iter()
                .filter_map(|item| item.ok())
                .filter(|item| item.file_type().is_file())
            {
                let path = entry.path();
                let relative = match path.strip_prefix(".") {
                    Ok(stripped) => stripped,
                    Err(_) => path,
                };
                if exclude_set.is_match(relative) {
                    continue;
                }
                if !include_glob.is_match(relative) {
                    continue;
                }
                let contents = std::fs::read_to_string(path)
                    .with_context(|| format!("reading {}", path.display()))?;
                if !contents.contains(&bulk.find) {
                    continue;
                }
                let rewritten = contents.replace(&bulk.find, &replacement);
                std::fs::write(path, rewritten)
                    .with_context(|| format!("writing {}", path.display()))?;
                count += 1;
            }
            println!(
                "[scaffold] bulk_rewrites: glob {} (find {}): touched {} file(s)",
                bulk.glob, bulk.find, count
            );
        }
        Ok(())
    }

    fn apply_path_renames(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        for rename in &manifest.path_renames {
            let from = Self::expand_placeholders(&rename.from, choices, manifest);
            let to = Self::expand_placeholders(&rename.to, choices, manifest);
            if !Path::new(&from).exists() {
                println!("[scaffold] path_renames: skipping missing {from}");
                continue;
            }
            if let Some(parent) = Path::new(&to).parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("mkdir -p {}", parent.display()))?;
            }
            std::fs::rename(&from, &to)
                .with_context(|| format!("renaming {from} -> {to}"))?;
            println!("[scaffold] path_renames: {from} -> {to}");
        }
        Ok(())
    }

    fn apply_generated_files(
        choices: &ConfigChoices,
        manifest: &TemplateManifest,
    ) -> Result<()> {
        for generated in &manifest.generated_files {
            let should_generate = Self::evaluate_when(&generated.when, choices)
                .ok_or_else(|| anyhow!("unknown when predicate: {}", generated.when))?;
            if !should_generate {
                continue;
            }

            let template_path = format!("tools/configure/{}", generated.template);
            let template_body = std::fs::read_to_string(&template_path)
                .with_context(|| format!("reading template {template_path}"))?;
            let rendered = Self::render_template(&template_body, choices, manifest);

            let destination = Self::expand_placeholders(&generated.to, choices, manifest);
            if let Some(parent) = Path::new(&destination).parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("mkdir -p {}", parent.display()))?;
            }
            std::fs::write(&destination, rendered)
                .with_context(|| format!("writing {destination}"))?;
            println!("[scaffold] generated_files: wrote {destination}");
        }
        Ok(())
    }

    fn apply_cargo_config(choices: &ConfigChoices) -> Result<()> {
        let Some(android_cargo_config) = &choices.android_cargo_config else {
            println!("[scaffold] cargo_config: skipped (no Android NDK configured)");
            return Ok(());
        };

        let directory = Path::new(".cargo");
        std::fs::create_dir_all(directory)
            .with_context(|| format!("mkdir -p {}", directory.display()))?;
        let destination = directory.join("config.toml");
        let contents = Self::render_cargo_config(android_cargo_config);
        std::fs::write(&destination, contents)
            .with_context(|| format!("writing {}", destination.display()))?;
        println!("[scaffold] cargo_config: wrote {}", destination.display());
        Ok(())
    }

    fn render_cargo_config(android_cargo_config: &AndroidCargoConfig) -> String {
        let ndk_root = android_cargo_config
            .ndk_root
            .display()
            .to_string()
            .replace('\\', "/");
        let host_tag = &android_cargo_config.host_tag;
        let api_level = android_cargo_config.android_api_level;
        let clang_suffix = if cfg!(windows) { ".cmd" } else { "" };
        let bin_directory = format!("{ndk_root}/toolchains/llvm/prebuilt/{host_tag}/bin");

        let targets: &[(&str, &str)] = &[
            ("aarch64-linux-android", "aarch64-linux-android"),
            ("armv7-linux-androideabi", "armv7a-linux-androideabi"),
            ("i686-linux-android", "i686-linux-android"),
            ("x86_64-linux-android", "x86_64-linux-android"),
        ];

        let mut output = String::new();
        output.push_str(
            "# Generated by tools/configure on first run from the local Android NDK path.\n\
             # See tools/configure/src/scaffold_engine.rs::render_cargo_config.\n\
             # API level is pinned to match minSdk in platform/android/app/build.gradle —\n\
             # change both together.\n\n",
        );

        for (cargo_target, clang_prefix) in targets {
            output.push_str(&format!(
                "[target.{cargo_target}]\n\
                 linker = \"{bin_directory}/{clang_prefix}{api_level}-clang{clang_suffix}\"\n\n"
            ));
        }

        output.push_str("[env]\n");
        for (cargo_target, clang_prefix) in targets {
            let target_underscored = cargo_target.replace('-', "_");
            output.push_str(&format!(
                "CC_{target_underscored} = \"{bin_directory}/{clang_prefix}{api_level}-clang{clang_suffix}\"\n\
                 CXX_{target_underscored} = \"{bin_directory}/{clang_prefix}{api_level}-clang++{clang_suffix}\"\n\
                 AR_{target_underscored} = \"{bin_directory}/llvm-ar\"\n\
                 \n"
            ));
        }

        output
    }

    fn apply_symlinks(choices: &ConfigChoices, manifest: &TemplateManifest) -> Result<()> {
        if !choices.branding.regenerate_symlinks {
            println!("[scaffold] symlinks: skipped (user declined)");
            return Ok(());
        }
        for symlink in &manifest.symlinks {
            Self::create_one_symlink(symlink)?;
        }
        Ok(())
    }

    fn create_one_symlink(symlink: &Symlink) -> Result<()> {
        let link_path = PathBuf::from(&symlink.link);
        if let Ok(metadata) = std::fs::symlink_metadata(&link_path) {
            if metadata.file_type().is_symlink() || metadata.is_file() {
                std::fs::remove_file(&link_path)
                    .with_context(|| format!("removing existing {}", link_path.display()))?;
            } else if metadata.is_dir() {
                std::fs::remove_dir_all(&link_path).with_context(|| {
                    format!("removing existing dir {}", link_path.display())
                })?;
            }
        }

        let result = Self::create_symlink_platform(&link_path, &symlink.target, &symlink.kind);
        match result {
            Ok(()) => {
                println!(
                    "[scaffold] symlinks: created {} -> {}",
                    symlink.link, symlink.target
                );
                Ok(())
            }
            Err(error) => {
                if cfg!(windows) {
                    eprintln!();
                    eprintln!(
                        "ERROR: failed to create symlink {} -> {}",
                        symlink.link, symlink.target
                    );
                    eprintln!("       {error}");
                    eprintln!();
                    eprintln!("On Windows, creating a symlink requires either:");
                    eprintln!("  - Developer Mode enabled");
                    eprintln!("    (Settings -> Privacy & Security -> For Developers)");
                    eprintln!("  - OR running this shell as Administrator");
                    eprintln!();
                    eprintln!(
                        "Once you enable one of those, re-run the configurator OR run"
                    );
                    eprintln!("  scripts\\fix-asset-symlinks.ps1");
                    eprintln!();
                }
                Err(error)
            }
        }
    }

    #[cfg(unix)]
    fn create_symlink_platform(link: &Path, target: &str, _kind: &str) -> Result<()> {
        std::os::unix::fs::symlink(target, link)
            .with_context(|| format!("creating unix symlink {}", link.display()))
    }

    #[cfg(windows)]
    fn create_symlink_platform(link: &Path, target: &str, kind: &str) -> Result<()> {
        if kind == "directory" {
            std::os::windows::fs::symlink_dir(target, link)
                .with_context(|| format!("creating windows directory symlink {}", link.display()))
        } else {
            std::os::windows::fs::symlink_file(target, link)
                .with_context(|| format!("creating windows file symlink {}", link.display()))
        }
    }

    fn run_cargo_check() -> Result<()> {
        println!("[scaffold] running cargo check --workspace");
        let output = std::process::Command::new("cargo")
            .args(["check", "--workspace"])
            .output()
            .context("invoking cargo check")?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!(
                "cargo check failed after scaffold:\n--- stderr ---\n{}\n\n\
                 The template is in a partially-applied state. To roll back:\n\
                 \n  git checkout -- . && git clean -fd\n\n\
                 The configurator did NOT self-destruct so you can fix the manifest and re-run.",
                stderr
            );
        }
        println!("[scaffold] cargo check: PASS");
        Ok(())
    }

    pub fn resolve_placeholder(field: &str, choices: &ConfigChoices) -> Result<String> {
        match field {
            "display_name" => Ok(choices.app_identity.display_name.clone()),
            "package_id" => Ok(choices.app_identity.package_id.clone()),
            "package_id_jni" => Ok(choices.app_identity.package_id.replace('.', "_")),
            "package_path" => Ok(choices.package_path()),
            "crate_name" => Ok(choices.app_identity.crate_name.clone()),
            "crate_name_snake" => Ok(choices.crate_name_snake()),
            "crate_name_upper_snake" => Ok(choices.crate_name_upper_snake()),
            "version" => Ok(choices.app_identity.version.clone()),
            other => Err(anyhow!("unknown placeholder field: {other}")),
        }
    }

    pub fn expand_placeholders(
        input: &str,
        choices: &ConfigChoices,
        manifest: &TemplateManifest,
    ) -> String {
        let mut output = input.to_string();
        for (key, token) in &manifest.placeholders {
            if let Ok(value) = Self::resolve_placeholder(key, choices) {
                output = output.replace(token, &value);
                output = output.replace(&format!("{{{key}}}"), &value);
            }
        }
        output
    }

    pub fn evaluate_when(predicate: &str, choices: &ConfigChoices) -> Option<bool> {
        match predicate {
            "always" => Some(true),
            "admob.application_id.is_some" => Some(choices.admob.application_id.is_some()),
            "admob.application_id.is_none" => Some(choices.admob.application_id.is_none()),
            "admob.test_device_ids.non_empty" => {
                Some(!choices.admob.test_device_ids.is_empty())
            }
            "subsystems.audio.true" => Some(choices.subsystems.audio),
            "subsystems.audio.false" => Some(!choices.subsystems.audio),
            "subsystems.haptics.true" => Some(choices.subsystems.haptics),
            "subsystems.haptics.false" => Some(!choices.subsystems.haptics),
            "subsystems.ads.true" => Some(choices.subsystems.ads),
            "subsystems.ads.false" => Some(!choices.subsystems.ads),
            "subsystems.persistence.true" => Some(choices.subsystems.persistence),
            "subsystems.persistence.false" => Some(!choices.subsystems.persistence),
            "subsystems.theme.true" => Some(choices.subsystems.theme),
            "subsystems.theme.false" => Some(!choices.subsystems.theme),
            "subsystems.publisher.true" => Some(choices.subsystems.publisher),
            "subsystems.publisher.false" => Some(!choices.subsystems.publisher),
            _ => None,
        }
    }

    fn is_subsystem_enabled(name: &str, choices: &ConfigChoices) -> bool {
        match name {
            "audio" => choices.subsystems.audio,
            "haptics" => choices.subsystems.haptics,
            "ads" => choices.subsystems.ads,
            "persistence" => choices.subsystems.persistence,
            "theme" => choices.subsystems.theme,
            "publisher" => choices.subsystems.publisher,
            _ => true,
        }
    }

    fn standard_exclude_globset() -> Result<GlobSet> {
        Self::build_exclude_globset(&[
            "target/**".to_string(),
            ".git/**".to_string(),
            "tools/configure/**".to_string(),
        ])
    }

    fn build_exclude_globset(patterns: &[String]) -> Result<GlobSet> {
        let mut builder = GlobSetBuilder::new();
        for pattern in patterns {
            builder.add(
                Glob::new(pattern)
                    .with_context(|| format!("compiling exclude glob {pattern}"))?,
            );
        }
        builder.build().context("building exclude globset")
    }

    fn strip_cargo_workspace_member(cargo_toml_path: &str, member_path: &str) -> Result<()> {
        Self::strip_cargo_line(cargo_toml_path, |line| {
            let trimmed = line.trim();
            let target = format!("\"{member_path}\"");
            trimmed == target || trimmed == format!("{target},")
        })
    }

    fn strip_cargo_workspace_dep(cargo_toml_path: &str, dep_name: &str) -> Result<()> {
        Self::strip_cargo_line(cargo_toml_path, |line| {
            line.trim_start().starts_with(&format!("{dep_name} ="))
                || line.trim_start().starts_with(&format!("{dep_name}="))
        })
    }

    fn strip_root_dep(cargo_toml_path: &str, dep_name: &str) -> Result<()> {
        Self::strip_cargo_line(cargo_toml_path, |line| {
            let trimmed = line.trim_start();
            trimmed.starts_with(&format!("{dep_name}.workspace"))
                || trimmed.starts_with(&format!("{dep_name} ="))
        })
    }

    fn strip_cargo_line<Predicate: Fn(&str) -> bool>(
        cargo_toml_path: &str,
        predicate: Predicate,
    ) -> Result<()> {
        let contents = std::fs::read_to_string(cargo_toml_path)
            .with_context(|| format!("reading {cargo_toml_path}"))?;
        let kept: Vec<&str> = contents.lines().filter(|line| !predicate(line)).collect();
        let mut rewritten = kept.join("\n");
        if !rewritten.ends_with('\n') {
            rewritten.push('\n');
        }
        std::fs::write(cargo_toml_path, rewritten)
            .with_context(|| format!("writing {cargo_toml_path}"))?;
        Ok(())
    }

    fn render_template(
        body: &str,
        choices: &ConfigChoices,
        manifest: &TemplateManifest,
    ) -> String {
        let mut rendered = Self::expand_placeholders(body, choices, manifest);
        rendered = rendered.replace(
            "{admob.application_id}",
            choices.admob.application_id.as_deref().unwrap_or(""),
        );
        rendered = rendered.replace(
            "{admob.banner_unit_id}",
            choices.admob.banner_unit_id.as_deref().unwrap_or(""),
        );
        rendered = rendered.replace(
            "{admob.interstitial_unit_id}",
            choices.admob.interstitial_unit_id.as_deref().unwrap_or(""),
        );
        rendered = rendered.replace(
            "{admob.rewarded_unit_id}",
            choices.admob.rewarded_unit_id.as_deref().unwrap_or(""),
        );
        rendered = rendered.replace(
            "{admob.test_device_ids}",
            &choices.admob.test_device_ids.join(","),
        );
        rendered
    }
}
