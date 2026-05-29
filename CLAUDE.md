# CLAUDE.md

## Template lifecycle

This is the **Bevy Cross-Platform Template**. The first action on any clone is to run the configurator:

    cargo run --bin configure --manifest-path tools/configure/Cargo.toml

The configurator rewrites placeholder tokens (`__APP_CRATE_NAME__`, `__APP_DISPLAY_NAME__`, etc.) and removes itself. Until it runs, `cargo check` will fail because the crate name is intentionally invalid.

## Workspace layout

Single-tier crate layout under `crates/` (no `puzzles/` glob). All crates are infrastructure / reusable subsystems. Root `Cargo.toml` lists members explicitly.

The `src/plugins.rs` file is the single source of plugin wiring. Each toggleable subsystem's `add_plugins` call is on its own line, marked with `// MANIFEST: subsystem=<name>`. The configurator reads this file to strip plugins for disabled subsystems.

## Code style

- Use full descriptive variable names, never abbreviations.
- Use `..Default::default()` instead of `..default()`.
- No decorative section separator comments.
- Helper functions are associated methods on a relevant type; no top-level free functions.
- Add `debug!()` logging at system entry points.
- Separate spawning logic from bundle construction.

## Subsystem opt-outs

Each subsystem (audio, haptics, ads, persistence, theme) can be stripped at configure time. Cross-subsystem code in remaining template files must not break when a subsystem is dropped, or must be documented as a soft co-requirement in `template.manifest.toml`.

## Build commands

After configure:

- Dev build (desktop): `cargo run`
- Android debug APK: `./build.sh`
- Android release AAB: requires `platform/android/keystore.properties`
