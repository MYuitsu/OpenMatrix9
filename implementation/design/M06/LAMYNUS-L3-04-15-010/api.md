# LAMYNUS-L3-04-15-010 — Settings Associative Edit And Mass

## Command

- feature id: `SettingsMass`
- aliases: none
- option row: `Material=`, `Enter`, `Cancel`

## API

| function | contract |
| --- | --- |
| `settings::associative::ProngFeature` | feature id, row, params, sites, bodies, volume |
| `settings::associative::rebuild_prong_feature` | recompute after the shared row changes; added/removed/kept |
| `settings::associative::FeatureMassPart / settings_mass` | per-feature volume into the shared metal density owner |
| `session::settings_commands::SettingsMassReport` | features, excluded_cutters, grams, dwt, text |

## Errors

- `SettingsMass before any feature` → `missing settings mass features`
- `only a cutter committed, SettingsMass` → `missing settings mass features (a cutter never adds mass)`
- `SettingsMass material=unobtainium` → `missing metal material`
- `SettingsMass extra=1` → `invalid settings mass option`

## Evidence

- `cargo check -p lamynus-core -j 2` exit 0 (2.08 s, 0 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/check-core.log`
- `cargo check -p lamynus-app -j 2` exit 0 (0.36 s, 0 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/check-app.log`
- `cargo test -p lamynus-core --lib -j 2 settings::` exit 0 (2.93 s, 90 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/core-settings.log`
- `cargo test -p lamynus-core --test settings_family -j 2` exit 0 (4.41 s, 14 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/core-family.log`
- `cargo test -p lamynus-app --test settings_commands -j 2` exit 0 (40.86 s, 24 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/app-settings.log`
- `cargo test -p lamynus-core -j 2` exit 0 (56.63 s, 781 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-15-001/logs/core-all.log`

Every committed prong body carries the `lamynus.settings.prong` payload (feature id, prong id,
site and parameters); the editor and the settings mass read-out use it instead of guessing,
and a selection without it is refused. SettingsMass has no toolbar icon; it is a text
command, and the row end modes are options on the prong commands (`Ends=`, `Spacing=`).
