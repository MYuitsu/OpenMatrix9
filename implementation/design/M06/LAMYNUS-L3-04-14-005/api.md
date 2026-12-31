# LAMYNUS-L3-04-14-005 — Bezel Builder Under Bezel And Gallery

## Command

- feature id: `BuilderBezel`
- aliases: `BezelBuilder`, `Bezel Builder`, `gvBezelBuilder`
- option row: `Mode=UnderBezel`, `Mode=GalleryRail`, `Height=`, `Top=`, `Base=`, `Profile=`, `Placement=`, `Enter`, `Cancel`

## API

| function | contract |
| --- | --- |
| `settings::bezel::BezelParams.mode` | Under Bezel and Gallery Rail share the section builder |
| `settings::bezel::section` | under-bezel band shifted below the girdle; gallery rail ring below it |
| `settings::bezel::build` | same closed-ring and Boolean gates for both modes |
| `settings::bezel::clearance` | measures the pavilion cone a lower ring must clear |

## Errors

- `Base thickness below 0.1 mm` → `invalid bezel base thickness`
- `Scale 0` → `invalid bezel scale`

## Evidence

- `cargo test -p lamynus-core --lib settings::head -j 2` exit 0 (0.34 s, 12 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-14-001/logs/core_head.log`
- `cargo test -p lamynus-core --lib settings::bezel -j 2` exit 0 (0.21 s, 10 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-14-001/logs/core_bezel.log`
- `cargo test -p lamynus-app --test head_commands -j 2` exit 0 (1.16 s, 9 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-14-001/logs/app_head.log`
- `cargo test -p lamynus-core --lib -j 2` exit 0 (0.37 s, 171 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-14-001/logs/core_lib.log`
- `cargo check -p lamynus-app -j 2` exit 0 (1.85 s, 0 tests) → `implementation/evidence/M06/LAMYNUS-L3-04-14-001/logs/app_check.log`

Automated evidence only. The manual M06-UI review is not signed.
