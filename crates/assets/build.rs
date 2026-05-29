//! Build-time validation that every asset path constant declared in
//! `src/{brand,home_cards,icons,sfx}.rs` points to a file that actually
//! exists under the workspace `assets/` directory. Runs before the
//! crate compiles and panics with a list of missing files if any
//! referenced asset is absent — failing the build instead of letting
//! a missing asset surface as a runtime "couldn't load" warning.
//!
//! `window.rs` is intentionally not validated here: it uses
//! `include_bytes!`, which already fails compilation on a missing
//! file.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const PATH_MODULES: &[&str] = &[
    "src/brand.rs",
    "src/home_cards.rs",
    "src/icons.rs",
    "src/sfx.rs",
];

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets_dir = workspace_assets_dir(&manifest_dir);

    println!("cargo:rerun-if-changed={}", assets_dir.display());

    let mut missing: Vec<String> = Vec::new();
    for module in PATH_MODULES {
        let module_path = manifest_dir.join(module);
        println!("cargo:rerun-if-changed={}", module_path.display());

        // brand.rs is deleted when the publisher subsystem is stripped at
        // configure time. Skip it gracefully when it is absent.
        if !module_path.exists() {
            continue;
        }

        let content = fs::read_to_string(&module_path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", module_path.display()));
        for relative in extract_path_literals(&content) {
            let full = assets_dir.join(relative);
            if !full.is_file() {
                missing.push(format!("  {module} → {}", full.display()));
            }
        }
    }

    if !missing.is_empty() {
        panic!(
            "__APP_CRATE_NAME__-assets build: {} missing asset(s) — referenced by source constants but not present on disk:\n{}\n",
            missing.len(),
            missing.join("\n")
        );
    }
}

/// Walk up two levels from `crates/assets/` to reach the workspace
/// root, then descend into `assets/`.
fn workspace_assets_dir(manifest_dir: &Path) -> PathBuf {
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(|workspace_root| workspace_root.join("assets"))
        .expect("crates/assets/ should sit two levels under the workspace root")
}

/// Pull every relative path string out of a `pub const … &str = "…";`
/// declaration. Assumes each declaration sits on a single line — the
/// path-constant modules are formatted that way deliberately so this
/// extractor stays trivial.
fn extract_path_literals(content: &str) -> Vec<&str> {
    const MARKER: &str = r#"&str = ""#;
    content
        .lines()
        .filter_map(|line| {
            let start = line.find(MARKER)? + MARKER.len();
            let rest = &line[start..];
            let end = rest.find('"')?;
            Some(&rest[..end])
        })
        .collect()
}
