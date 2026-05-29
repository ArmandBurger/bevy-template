-- Setup save data, and settings persistence schema here.
--
-- Migration convention
-- --------------------
-- Each schema change is a numbered SQL file in this directory named
-- `NNNN_short_description.sql` (four-digit prefix, lower-snake-case body).
-- The runtime applies them in slice order exactly once each and remembers
-- the current version in `app_meta.schema_version`.
--
-- To add a new migration:
--   1. Create `migrations/0002_your_change.sql` with idempotent DDL
--      (CREATE TABLE IF NOT EXISTS, CREATE INDEX IF NOT EXISTS, etc.).
--   2. Append exactly one line to the `MIGRATIONS` slice in
--      `src/migration.rs`:
--
--        include_str!("../migrations/0002_your_change.sql"),
--
-- Never edit a shipped migration in place. Always add a new file that
-- ALTER TABLEs or CREATE TABLEs the schema forward. SQLite does not
-- support `ADD COLUMN IF NOT EXISTS`, so for column adds either gate on
-- a schema query or introduce a sibling table.
--
-- The `app_meta` table below is the generic key-value store the rest of
-- the crate builds on; the typed key-value accessor and the schema
-- version share it. The `settings` table stores one row per typed
-- setting keyed by a `SettingKey` enum variant — see
-- `src/settings.rs`. The `events` and `flags` tables back the event
-- log and named-flag APIs respectively; if you don't need them, delete
-- the matching CREATE TABLE statement here and the matching wrapper
-- struct in `src/store.rs`.

CREATE TABLE IF NOT EXISTS app_meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    kind        TEXT    NOT NULL,
    payload     TEXT,
    recorded_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS events_recorded_at_idx
    ON events (recorded_at);

CREATE TABLE IF NOT EXISTS flags (
    name   TEXT PRIMARY KEY,
    set_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
