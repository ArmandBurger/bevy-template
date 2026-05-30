# Manual configuration runbook

This is the by-hand equivalent of running the configurator:

    cargo run --bin configure --manifest-path tools/configure/Cargo.toml

Use it when the tool cannot run (no Rust toolchain yet, a broken `inquire`
prompt, CI, or simply preferring to drive the edits yourself). It reproduces
exactly what `tools/configure/src/scaffold_engine.rs::apply()` does, followed by
`self_destruct.rs`.

**You are an agent executing these steps.** Follow the phases top to bottom and
**do not reorder them** — the order is load-bearing. Three places will silently
produce a broken project if reordered, and each is flagged with `⚠` where it
matters:

- subsystem Cargo-strips (Phase 1) must run **before** the token rewrites
  (Phases 4–5), because they match the *raw* `__APP_CRATE_NAME__-*` tokens;
- the Java `package` rewrites (Phase 4) must run **before** the Java directory
  is moved (Phase 6);
- the crate-name token sweep (Phase 5) replaces the longest tokens safely
  regardless of order, but is presented in the engine's order anyway.

End state: the project builds (`cargo check --workspace` passes), all
placeholder tokens are gone, and the configurator + manifest are deleted.

---

## Inputs

Fill this table once, up front. Every later phase references these values and
their derived forms. **If a value is left blank, interview the user for it
before proceeding** — explain the field using its validation rule, then record
the answer here.

| Key                  | Meaning                                  | Example                | Validation rule (enforced by the tool)                                              |
|----------------------|------------------------------------------|------------------------|-------------------------------------------------------------------------------------|
| `display_name`       | App name shown in the launcher / window  | `My Cool App`          | Non-empty (after trim).                                                              |
| `package_id`         | Android package ID (reverse-DNS)         | `com.acme.coolapp`     | Lowercase, **at least one dot**; each segment matches `[a-z][a-z0-9_]*`.             |
| `crate_name`         | Cargo crate name (kebab-case)            | `my-cool-app`          | Matches `[a-z][a-z0-9-]*` (starts lowercase; only `a-z`, `0-9`, `-`).               |
| `version`            | Initial semantic version                 | `0.1.0` (default)      | Exactly `MAJOR.MINOR.PATCH`, each a non-negative integer.                            |

Optional AdMob block — only if shipping real ad units (otherwise Google's public
test IDs are used, which are safe to ship for testing):

| Key                     | Meaning                          | Default when blank |
|-------------------------|----------------------------------|--------------------|
| `admob.application_id`  | AdMob application ID             | unset (no `ads.properties` written) |
| `admob.banner_unit_id`  | Banner ad unit ID               | empty string        |
| `admob.interstitial_unit_id` | Interstitial ad unit ID    | empty string        |
| `admob.rewarded_unit_id`| Rewarded ad unit ID             | empty string        |
| `admob.test_device_ids` | Comma-separated device IDs      | empty (no `test-devices.properties` written) |

Subsystem toggles — all **ON** by default. Turn one OFF only after reading the
soft co-requirement warnings in Phase 1:

| Subsystem     | Default | Notes |
|---------------|---------|-------|
| `audio`       | ON      | |
| `haptics`     | ON      | requires `persistence` |
| `ads`         | ON      | disabling leaves Android Java wiring behind — see Phase 10 caveat |
| `persistence` | ON      | |
| `theme`       | ON      | |
| `publisher`   | auto    | ON iff a publisher SVG is supplied in Phase 3 |

Branding (all optional) and Android cross-compile:

| Key                          | Meaning                                                  |
|------------------------------|----------------------------------------------------------|
| `publisher_svg`              | Path to a publisher/brand SVG (enables `publisher`)      |
| `launcher_framed_svg`        | Path to a framed launcher-icon SVG                       |
| `launcher_fullbleed_svg`     | Path to a fullbleed launcher-icon SVG                    |
| `ndk_root`                   | Android NDK root (for `.cargo/config.toml`); blank = skip |

### Derived values

Compute these once from the inputs above. They are used verbatim throughout.

| Derived                    | Formula                                            | Example (`com.acme.coolapp`, `my-cool-app`) |
|----------------------------|----------------------------------------------------|---------------------------------------------|
| `crate_name_snake`         | `crate_name` with `-` → `_`                        | `my_cool_app`                               |
| `crate_name_upper_snake`   | `crate_name_snake` uppercased                      | `MY_COOL_APP`                               |
| `package_path`             | `package_id` with `.` → `/`                        | `com/acme/coolapp`                          |
| `package_id_jni`           | `package_id` with `.` → `_`                        | `com_acme_coolapp`                          |

---

## Phase 0 — Pre-flight

Mirrors `ScaffoldEngine::validate`.

1. Confirm you are at the **template repo root** (the directory containing
   `Cargo.toml`, `crates/`, `platform/`, and `template.manifest.toml`).
2. Confirm `.git/` is intact. It is the rollback net: if anything goes wrong,
   `git checkout -- . && git clean -fd` restores the pristine template.
3. The inputs table above is filled (no blanks the user still needs to answer).

Note: an un-configured tree intentionally **does not** `cargo check` — the root
`Cargo.toml` carries `version = "__APP_VERSION__"`, which is invalid semver and
fails Cargo's manifest parse. That is by design, not corruption. The first time
the workspace is expected to check cleanly is Phase 10.

---

## Phase 1 — Subsystem opt-outs ⚠ before any token rewrite

Mirrors `ScaffoldEngine::apply_subsystems`. **If every subsystem is kept (the
common case), do only step 1 (read the warnings) and skip the rest.**

> ### ⚠ Read before disabling anything — soft co-requirements
>
> The root-`Cargo.toml` strips below only touch the **workspace root**. They do
> **not** remove a disabled subsystem's dependency from individual crate
> `Cargo.toml`s. These in-crate couplings will break the build if you disable
> the named subsystem without also handling them:
>
> - `crates/views/Cargo.toml` requires **`haptics`** (buttons fire `HapticEvent`)
>   and **`theme`** (`palette::brand` colors).
> - `crates/states/Cargo.toml` requires **`persistence`** (`PrivacyGatePlugin`
>   reads `PrivacyAcknowledgedAtSetting`).
> - `crates/haptics/Cargo.toml` requires **`persistence`** (`HapticEvent::dispatch`
>   reads `HapticsProfileSetting`).
>
> Before disabling such a subsystem: strip the dependent crate too, gate the
> coupling behind a Cargo feature, or accept the constraint and document it.

For each subsystem you are **disabling**, do both of the following.

**1a. Delete its files/dirs** (`when_disabled_delete`):

| Subsystem     | Delete |
|---------------|--------|
| `audio`       | `crates/audio`, `assets/sfx` |
| `haptics`     | `crates/haptics` |
| `ads`         | `crates/ads`, `platform/android/app/src/main/java/com/example/bevytemplate/AdsManager.java`, `platform/android/test-devices.properties`, `platform/android/ads.properties` |
| `persistence` | `crates/persistence` |
| `theme`       | `crates/theme` |
| `publisher`   | `assets/branding/publisher.svg`, `crates/assets/src/brand.rs` |

(Skip any path that does not exist — e.g. `ads.properties` only exists if it was
generated.)

**1b. Strip its lines from the root `Cargo.toml`.** ⚠ At this point the rewrites
have **not** run, so the file still contains the **raw** `__APP_CRATE_NAME__-*`
tokens — match those verbatim, **not** the final crate name. (Expanding first
and matching e.g. `my-cool-app-audio` against a line that still reads
`__APP_CRATE_NAME__-audio` matches nothing and leaves a dependency pointing at a
crate you just deleted. This was a real bug in the tool.)

For each disabled subsystem remove, from the **root `Cargo.toml`**:

- the workspace member line — the array entry equal to `"crates/<subsystem>"`
  (with or without a trailing comma); and
- the workspace-dependency line and the root-dependency line whose key is
  `__APP_CRATE_NAME__-<subsystem>` (i.e. lines starting with
  `__APP_CRATE_NAME__-<subsystem> =` or `__APP_CRATE_NAME__-<subsystem>.workspace`).

Token per subsystem: `__APP_CRATE_NAME__-audio`, `__APP_CRATE_NAME__-haptics`,
`__APP_CRATE_NAME__-ads`, `__APP_CRATE_NAME__-persistence`,
`__APP_CRATE_NAME__-theme`. (`publisher` has no crate; it strips no Cargo lines.)

---

## Phase 2 — Strip subsystem marker lines

Mirrors `ScaffoldEngine::strip_marker_lines`. In every `.rs` file (walk the
tree, **excluding** `target/`, `.git/`, `tools/configure/`):

- Find lines containing `// MANIFEST: subsystem=<name>`.
- For a **disabled** `<name>`: delete the whole line.
- For an **enabled** `<name>`: keep the line as-is.

`<name>` is read as the run of `[A-Za-z0-9_]` immediately after the marker
prefix. If every subsystem is enabled, no lines are removed. `src/plugins.rs` is
the principal file carrying these markers (one per toggleable `add_plugins`
call), plus any module declarations marked the same way.

---

## Phase 3 — Branding assets

Mirrors `ScaffoldEngine::apply_branding`. All steps optional — skip cleanly if
the corresponding input is blank.

1. If `publisher_svg` given: copy it to `assets/branding/publisher.svg`
   (create `assets/branding/` if missing). Supplying this is what flips the
   `publisher` subsystem ON.
2. If `launcher_framed_svg` given: copy it to
   `assets/branding/launcher_framed.svg`.
3. If `launcher_fullbleed_svg` given: copy it to
   `assets/branding/launcher_fullbleed.svg`.
4. If **both** launcher SVGs were supplied **and** both `inkscape` and `convert`
   (ImageMagick) are on `PATH`, optionally run
   `bash scripts/generate-android-icons.sh` to regenerate every density bucket
   from the new sources. Skip if the tools are absent.

---

## Phase 4 — Explicit per-file rewrites

Mirrors `ScaffoldEngine::apply_rewrites`. Apply each find → replace to the named
file. `find` strings are literal; replacement is the input/derived value named.
Skip any file that does not exist (e.g. a crate removed in Phase 1).

| File | Find | Replace with |
|------|------|--------------|
| `Cargo.toml` | `__APP_CRATE_NAME_SNAKE__` | `crate_name_snake` |
| `Cargo.toml` | `__APP_CRATE_NAME__` | `crate_name` |
| `Cargo.toml` | `__APP_VERSION__` | `version` |
| `src/main.rs` | `__APP_CRATE_NAME_SNAKE__` | `crate_name_snake` |
| `src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/ads/src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/assets/src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/core/src/app.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/core/src/app.rs` | `__APP_CRATE_NAME__` | `crate_name` |
| `crates/haptics/src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/lifecycle/src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/views/src/splash.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/views/src/home.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/windowing/src/lib.rs` | `__APP_DISPLAY_NAME__` | `display_name` |
| `crates/persistence/src/database.rs` | `com.example.bevytemplate` | `package_id` |
| `crates/persistence/src/database.rs` | `__APP_CRATE_NAME__` | `crate_name` |
| `crates/ads/src/android.rs` | `com_example_bevytemplate` | `package_id_jni` |
| `crates/insets/src/android.rs` | `com_example_bevytemplate` | `package_id_jni` |
| `crates/lifecycle/src/android.rs` | `com_example_bevytemplate` | `package_id_jni` |
| `crates/layout/src/android.rs` | `com_example_bevytemplate` | `package_id_jni` |
| `platform/android/app/build.gradle` | `com.example.bevytemplate` | `package_id` |
| `platform/android/app/build.gradle` | `__APP_VERSION__` | `version` |
| `platform/android/app/src/main/AndroidManifest.xml` | `__APP_CRATE_NAME_SNAKE__` | `crate_name_snake` |
| `platform/android/app/src/main/res/values/strings.xml` | `__APP_DISPLAY_NAME__` | `display_name` |
| `platform/android/settings.gradle` | `__APP_DISPLAY_NAME__` | `display_name` |
| `platform/android/app/src/main/java/com/example/bevytemplate/MainActivity.java` | `__APP_CRATE_NAME_SNAKE__` | `crate_name_snake` |
| `platform/android/app/src/main/java/com/example/bevytemplate/MainActivity.java` | `com.example.bevytemplate` | `package_id` |
| `platform/android/app/src/main/java/com/example/bevytemplate/AdsManager.java` | `com.example.bevytemplate` | `package_id` |
| `platform/android/app/src/main/java/com/example/bevytemplate/AdsManager.java` | `com_example_bevytemplate` | `package_id_jni` |
| `assets/android-res/values/strings.xml` | `__APP_DISPLAY_NAME__` | `display_name` |
| `assets/android-res/values/themes.xml` | `__APP_CRATE_NAME_SNAKE__` | `crate_name_snake` |

⚠ The two `*.java` files are still at the **old** `com/example/bevytemplate/`
path here — these rewrites target that old location and **must** run before
Phase 6 moves the directory. If `ads` was disabled, `AdsManager.java` was
deleted in Phase 1; skip its rows.

---

## Phase 5 — Bulk crate-name token sweep

Mirrors `ScaffoldEngine::apply_bulk_rewrites`. Walk every file matching the glob
`**/*.{rs,toml,gradle,xml,java,sh,md}`, **excluding** `target/**`, `.git/**`,
`tools/configure/**`, `docs/superpowers/**`, and `CLAUDE.md`. In each matching
file, perform these three literal replacements:

1. `__APP_CRATE_NAME__` → `crate_name`
2. `__APP_CRATE_NAME_UPPER_SNAKE__` → `crate_name_upper_snake`
3. `__APP_CRATE_NAME_SNAKE__` → `crate_name_snake`

Order is safe in either direction: `__APP_CRATE_NAME__` ends in `NAME__`, whereas
the snake/upper tokens read `NAME_SNAKE__` / `NAME_UPPER_SNAKE__` — so
`__APP_CRATE_NAME__` is **not** a substring of the longer tokens and replacing it
first does not corrupt them.

`CLAUDE.md` is excluded on purpose: its only occurrences of these tokens are
illustrative prose documenting the placeholder system, not real placeholders.

---

## Phase 6 — Java package directory rename ⚠ after Phases 4–5

Mirrors `ScaffoldEngine::apply_path_renames`. Move:

    platform/android/app/src/main/java/com/example/bevytemplate
      → platform/android/app/src/main/java/{package_path}

Create the destination's parent directories first. Example: for
`package_id = com.acme.coolapp`, the destination is
`platform/android/app/src/main/java/com/acme/coolapp`. The `package …;`
statements inside the `.java` files were already rewritten in Phase 4 while the
files still sat at the old path.

---

## Phase 7 — Generated property files

Mirrors `ScaffoldEngine::apply_generated_files`. Write the gitignored,
release/machine-local property files.

**Always** write `platform/android/keystore.properties` with this body verbatim
(commented placeholders the user fills later):

    # Release signing credentials (gitignored). Populate with your own values:
    #
    # storeFile=/absolute/path/to/your-release.p12
    # storePassword=your-keystore-password
    # keyAlias=your-key-alias
    # keyPassword=your-key-password
    #
    # For instructions on creating a release keystore, see docs/publishing.md.

**Only if `admob.application_id` is set**, write `platform/android/ads.properties`
(substitute each `{admob.*}`; an unset optional unit ID becomes an empty string):

    # Real AdMob unit IDs (gitignored, release-only).
    # Falls back to Google's public test IDs when this file is absent.
    adApplicationId={admob.application_id}
    adBannerUnitId={admob.banner_unit_id}
    adInterstitialUnitId={admob.interstitial_unit_id}
    adRewardedUnitId={admob.rewarded_unit_id}

**Only if `admob.test_device_ids` is non-empty**, write
`platform/android/test-devices.properties` (join the IDs with commas):

    # AdMob test device IDs (gitignored, machine-local).
    # Real ad units serve test creatives to listed devices.
    testDeviceIds={admob.test_device_ids}

---

## Phase 8 — Android cross-compile cargo config

Mirrors `ScaffoldEngine::apply_cargo_config`. **Only if `ndk_root` was supplied**
(otherwise skip — desktop builds do not need it). Write `.cargo/config.toml`.

Pick `host_tag` from your build host:

| Host OS / arch          | `host_tag`       |
|-------------------------|------------------|
| Linux x86_64            | `linux-x86_64`   |
| macOS x86_64            | `darwin-x86_64`  |
| macOS arm64             | `darwin-arm64`   |
| Windows x86_64          | `windows-x86_64` |

Let `bin = {ndk_root}/toolchains/llvm/prebuilt/{host_tag}/bin` (forward slashes
even on Windows), `api = 26`, and `clang_suffix = .cmd` on Windows else empty.
The four Android targets and their clang prefixes:

| Rust target               | clang prefix              |
|---------------------------|---------------------------|
| `aarch64-linux-android`   | `aarch64-linux-android`   |
| `armv7-linux-androideabi` | `armv7a-linux-androideabi`|
| `i686-linux-android`      | `i686-linux-android`      |
| `x86_64-linux-android`    | `x86_64-linux-android`    |

File shape (one `[target.…]` block per target, then one `[env]` section):

    # Generated by tools/configure on first run from the local Android NDK path.
    # See tools/configure/src/scaffold_engine.rs::render_cargo_config.
    # API level is pinned to match minSdk in platform/android/app/build.gradle —
    # change both together.

    [target.aarch64-linux-android]
    linker = "{bin}/aarch64-linux-android26-clang{clang_suffix}"

    [target.armv7-linux-androideabi]
    linker = "{bin}/armv7a-linux-androideabi26-clang{clang_suffix}"

    [target.i686-linux-android]
    linker = "{bin}/i686-linux-android26-clang{clang_suffix}"

    [target.x86_64-linux-android]
    linker = "{bin}/x86_64-linux-android26-clang{clang_suffix}"

    [env]
    CC_aarch64_linux_android = "{bin}/aarch64-linux-android26-clang{clang_suffix}"
    CXX_aarch64_linux_android = "{bin}/aarch64-linux-android26-clang++{clang_suffix}"
    AR_aarch64_linux_android = "{bin}/llvm-ar"

    CC_armv7_linux_androideabi = "{bin}/armv7a-linux-androideabi26-clang{clang_suffix}"
    CXX_armv7_linux_androideabi = "{bin}/armv7a-linux-androideabi26-clang++{clang_suffix}"
    AR_armv7_linux_androideabi = "{bin}/llvm-ar"

    CC_i686_linux_android = "{bin}/i686-linux-android26-clang{clang_suffix}"
    CXX_i686_linux_android = "{bin}/i686-linux-android26-clang++{clang_suffix}"
    AR_i686_linux_android = "{bin}/llvm-ar"

    CC_x86_64_linux_android = "{bin}/x86_64-linux-android26-clang{clang_suffix}"
    CXX_x86_64_linux_android = "{bin}/x86_64-linux-android26-clang++{clang_suffix}"
    AR_x86_64_linux_android = "{bin}/llvm-ar"

The `[env]` keys use the target name with `-` → `_`. `AR` is always `llvm-ar`
(no API suffix). If your build host is none of the four above, skip this file and
add it by hand later if you need Android cross-compilation.

---

## Phase 9 — Android assets symlink

Mirrors `ScaffoldEngine::apply_symlinks`. Create a **directory** symlink:

    platform/android/app/src/main/assets  →  ../../../../../assets

If a file or directory already exists at that path, remove it first. On Windows
this requires Developer Mode enabled (Settings → Privacy & Security → For
Developers) or an Administrator shell; if it fails, the project ships
`scripts/fix-asset-symlinks.ps1` to repair it later. Git on Windows often
materializes this symlink as a plain text file, which breaks the Gradle build —
so always recreate it.

---

## Phase 10 — Verify, then remove tooling

Mirrors `ScaffoldEngine::run_cargo_check` + `SelfDestruct::run`. **Verify first;
only delete tooling once `cargo check` passes.**

### Verify

1. **Residual placeholder sweep.** Search the tree (exclude `.git/` and
   `target/`) for any leftover token or seed string. Expect **zero** hits except
   the deliberate exceptions noted below:

   - `__APP_CRATE_NAME__`
   - `__APP_CRATE_NAME_SNAKE__`
   - `__APP_CRATE_NAME_UPPER_SNAKE__`
   - `__APP_DISPLAY_NAME__`
   - `__APP_PACKAGE_ID__`
   - `__APP_PACKAGE_PATH__`
   - `__APP_VERSION__`
   - `com.example.bevytemplate`
   - `com_example_bevytemplate`
   - `bevytemplate`

   Allowed remaining hits: `CLAUDE.md` (illustrative prose) and anything under
   `tools/configure/` (about to be deleted).

2. **`cargo check --workspace`** — must pass. If it fails, the tree is in a
   partially-applied state; roll back with:

       git checkout -- . && git clean -fd

   then fix the offending phase and re-run from there. Git is the rollback net —
   do **not** delete tooling until this is green.

3. *(Optional)* Android smoke build: `./build.sh` (debug APK).

   > ⚠ **Ads-disabled caveat.** If you disabled `ads` in Phase 1, the AdMob
   > wiring in `platform/android/app/src/main/java/.../MainActivity.java`,
   > `platform/android/app/build.gradle`, and
   > `platform/android/app/src/main/AndroidManifest.xml` was **not** stripped
   > (a known v1 limitation of the tool too). Remove those references by hand
   > before `./build.sh`, or the Gradle Java compile fails.

### Remove tooling (after `cargo check` is green)

1. Delete `template.manifest.toml`.
2. Delete `tools/configure/`. If `tools/` is now empty, delete it too.
3. This runbook (`docs/MANUAL_CONFIGURATION.md`) is now spent — you may delete
   it as well, or keep it as a record of how the project was configured.

### Next steps

    git status                                # review what changed
    git add -A
    git commit -m "configure: initialise project from template"
    rm -rf .git && git init                   # optional: start fresh history
    cargo run                                 # launch the dev build
    ./build.sh                                # build an Android debug APK
