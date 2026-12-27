# OpenMatrix9 cross-platform.13

[Public prerelease](https://github.com/MYuitsu/OpenMatrix9/releases/tag/preview-v0.3.6-202610211407-cross-platform.13) from main at `413e93b3627be367bb47818abc56f45921c2cfe1`, published 2026-12-19T01:38:30Z. [GitHub Actions run 22](https://github.com/MYuitsu/OpenMatrix9/actions/runs/50421635867) passed all six jobs, including the Windows native exchange build and publication.

## Download verification

All four public downloads matched their GitHub asset sizes, SHA-256 digests and the [shared SHA-256 manifest](https://github.com/MYuitsu/OpenMatrix9/releases/download/preview-v0.3.6-202610211407-cross-platform.13/SHA256SUMS.txt). ZIP integrity checks passed and the Linux tarball was read through to the end. Each archive contains the expected executable.

| Download | Bytes | SHA-256 |
| --- | ---: | --- |
| [OpenMatrix9-0.3.6-202610211407-All-in-One-Linux-x64.tar.gz](https://github.com/MYuitsu/OpenMatrix9/releases/download/preview-v0.3.6-202610211407-cross-platform.13/OpenMatrix9-0.3.6-202610211407-All-in-One-Linux-x64.tar.gz) | 58423488 | `01c3143f5921eb70fad037764c9ae2977f851d966b38e9e9b2c8cb8dc489293a` |
| [OpenMatrix9-0.3.6-202610211407-All-in-One-Windows-x64.zip](https://github.com/MYuitsu/OpenMatrix9/releases/download/preview-v0.3.6-202610211407-cross-platform.13/OpenMatrix9-0.3.6-202610211407-All-in-One-Windows-x64.zip) | 47888722 | `7c0a70ad75ad2b0c7dbd4e66a75d0b0993f9a1e99420aca53ba99ec932021e62` |
| [OpenMatrix9-0.3.6-202610211407-All-in-One-macOS-arm64.zip](https://github.com/MYuitsu/OpenMatrix9/releases/download/preview-v0.3.6-202610211407-cross-platform.13/OpenMatrix9-0.3.6-202610211407-All-in-One-macOS-arm64.zip) | 45711247 | `d8974d3208ca9607e6ccb21ef6a4bb8dcd65568bd3dbadb4c0db62d65addabd1` |
| [OpenMatrix9-0.3.6-202610211407-Standalone-Windows-x64.zip](https://github.com/MYuitsu/OpenMatrix9/releases/download/preview-v0.3.6-202610211407-cross-platform.13/OpenMatrix9-0.3.6-202610211407-Standalone-Windows-x64.zip) | 42704273 | `061263c434d2523db0b823fd21e9b1a98ddb659215a36cd61068782c67a365c8` |

## Scope

The Windows package passed the launch and menu smoke checks. AutoCheckMenu reported 82 passes, five commands requiring input, zero errors and five slow commands. This verification did not exercise interactive hardware GPU sessions on all target desktops. The macOS package uses ad-hoc signing.
