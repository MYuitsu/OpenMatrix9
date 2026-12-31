# LAMYNUS-L3-04-15-006 — Bead On Curve Milgrain

## Command

- feature id: `BuilderBeadOnCrv`
- aliases: `BeadOnCurve`, `BeadOnCrv`, `Milgrain`
- option row: `Start=`, `End=`, `Spacing=`, `Count=`, `Size=`, `Taper=`, `Enter`, `Cancel`

## API

| function | contract |
| --- | --- |
| `settings::bead::BeadOnCurveParams` | start/end fraction, spacing or count, start/end size, taper, roll, z offset, mirror, direction F4|Down|Object |
| `settings::bead::bead_on_curve` | curve + params -> BeadCurve {beads, span, spacing} |
| `settings::bead::build_bead_bodies` | one closed body per bead |

## Errors

- `no curve selected` → `missing bead guide curve`
- `Spacing=0` → `invalid bead spacing`
- `Start=0.8, End=0.2` → `invalid bead range`
- `Count=1` → `invalid bead count`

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
