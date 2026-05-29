use std::env;
use std::path::PathBuf;

use anyhow::Result;

mod config_choices;
mod manifest;
mod prompts;
mod scaffold_engine;
mod self_destruct;

use manifest::TemplateManifest;
use prompts::Prompts;
use scaffold_engine::ScaffoldEngine;
use self_destruct::SelfDestruct;

const HELP_TEXT: &str = "\
configure — one-shot template scaffolder

USAGE:
    cargo run --bin configure --manifest-path tools/configure/Cargo.toml

This binary is a one-shot scaffolder. It walks you through prompts
(app name, package ID, AdMob IDs, subsystem toggles), rewrites the
project in place, runs cargo check --workspace as a smoke test, then
removes itself + template.manifest.toml.

PREREQUISITES:
    - Run from the template repo root.
    - The template's .git/ must be intact — if cargo check fails after
      scaffolding, `git checkout -- . && git clean -fd` rolls back.

After this binary exits successfully, it will not exist anymore.
";

fn main() -> Result<()> {
    if env::args().any(|argument| argument == "--help" || argument == "-h") {
        println!("{HELP_TEXT}");
        return Ok(());
    }
    Configurator::run()
}

struct Configurator;

impl Configurator {
    fn run() -> Result<()> {
        let manifest_path = PathBuf::from("template.manifest.toml");
        let manifest = TemplateManifest::load(&manifest_path)?;
        println!(
            "Loaded manifest with {} placeholders, {} rewrites, {} subsystems",
            manifest.placeholders.len(),
            manifest.rewrites.len(),
            manifest.subsystems.len()
        );

        let choices = Prompts::run()?;
        ScaffoldEngine::apply(&choices, &manifest)?;
        SelfDestruct::run(&choices)?;
        Ok(())
    }
}
