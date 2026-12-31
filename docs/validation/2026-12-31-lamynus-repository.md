# Lamynus repository migration · 31 December 2026

[Kế hoạch chuyển đổi](../lamynus-migration.vi.md) · [Repository](https://github.com/MYuitsu/Lamynus) · [Public README change](https://github.com/MYuitsu/Lamynus/commit/11ec101a64cdcd31954f1c0476ea6ec465a4aa6a)

## GitHub and Git

Renamed the existing repository in place and updated its description. GitHub repository ID `1406895673`, owner `MYuitsu`, public visibility and default branch `main` stayed the same. No Pages site was configured. The working branch was `codex/integrate-pr11` at `5205a43d4`. Its linked worktree and the current checkout share Git remote configuration. Updated the fetch and push URLs of `origin` to `https://github.com/MYuitsu/Lamynus.git`.

| Verification | Result |
| --- | --- |
| Compare `git ls-remote --refs --heads --tags` before and immediately after rename | All 12 branch and 21 tag names and object IDs matched. `main` remained at `cfa70f19780e938d2517099944d0c0aaea2cf8dd`. |
| Compare GitHub release IDs, tag names and attached asset IDs | Same 14 releases and 62 assets. No package was replaced or created. This check did not download or rehash binaries. |
| Publish only the approved README changes | Used the original `main` tree plus `README.md`, `README.en.md` and `README.vi.md`. Checked tree `aef9df365418b61cccb41ad3c3205655556a661d` before updating the branch. No force, no changes from the local index. |
| Fetch and compare `main` after publication | Only `main` advanced, to `11ec101a64cdcd31954f1c0476ea6ec465a4aa6a`. All three README blobs matched the prepared files. The existing 28 and 14 local lines in the default and Vietnamese editions stayed local. |
| Old and new addresses | Old Git URL returned the same refs at rename. Old repository page redirected to Lamynus, HTTP 200. New Releases and raw main README returned HTTP 200. The former API endpoint returned HTTP 301. |

On that README commit, case-insensitive literal `git grep -Il -i -F` found `Lamynus` in 7,556 tracked text files, including 49 under `crates/`. The old repository slug appeared in 47 files. These include historical records, paths, manifests, tests and names of published assets. The counts do not measure UI labels or legal exposure.

## Local verification

Windows, Python 3.13.5, Windows PowerShell. The changes below remain in the working tree. URL corrections in installation and build documentation, launcher and CI fixtures preserve the existing filenames. Production Rust, C++, CAD commands, data formats, installed copies and release artifacts were untouched.

| Check | Result |
| --- | --- |
| `tools/tests/launcher-update-tests.ps1` | 31 checks passed, including rejection of another repository's release page or checksum. |
| `tools/tests/launcher-auto-update-tests.ps1` | 24 checks passed with test bundles and isolated profiles. No real host upgrade. |
| `Get-LamynusReleaseFeed`, `Find-LamynusUpdate`, `Assert-LamynusUpdate` | The local script read 14 releases from the Lamynus API. With test version `0.0.1`, it selected and validated the URL for `Lamynus-0.3.5-202610121520-SetupLauncher-Windows-x64.zip`. No download or installation. Existing scripts that disable redirects and compare exact URLs can miss updates. |
| `python -m unittest tools.tests.test_ci_build_record tools.tests.test_release_package tools.tests.test_timestamp_release tools.tests.test_public_source_audit` | 26 tests passed with the approved reference fixture. The first run reported seven errors including subtests because the checkout lacked the PDF. Restored the exact bytes temporarily from `5011bab58:ref/rhino5/windows_pdf_user_s_guide.pdf`, checked 13,533,999 bytes and SHA-256 `f42df0ecced753d98afcf93c5442597fe842df75efb03b321170e11790fa84ce`, then removed the temporary file. A repeat run needs this fixture. |
| `python -m unittest tools.tests.test_standalone_ci_package` | 8 tests passed with synthetic Windows package contents. |
| `python tools/public_source_audit.py` | 603 icon bindings, 602 SVG files, zero errors. Scope is the script's normal public-source checks. |

## CI and release status

The [README run](https://github.com/MYuitsu/Lamynus/actions/runs/52888832087) passed the source job. Publication was skipped. Compared with the [parent run](https://github.com/MYuitsu/Lamynus/actions/runs/52466636262), Windows again failed to find `OpenNURBS.vcxproj` and Linux again reported unresolved FreeType symbols in `lamynus-native-brep-worker`. macOS could not locate the openNURBS static library. The parent macOS job was cancelled, so that comparison is unavailable. Check `tools/ci/build-native-exchange.ps1`, `tools/ci/build-standalone-macos.sh` and `crates/lamynus-kernel/build.rs` before packaging. No native fixes, release approval or runtime acceptance are claimed.

<a id="rights"></a>

## Danh mục rà soát ban đầu

| Đối tượng | Đã xác minh trong phạm vi này | Còn cần đối chiếu |
| --- | --- | --- |
| Tên Lamynus | GitHub chấp nhận tên kho. Tra web sơ bộ thấy một tên doanh nghiệp tương tự trong [danh sách PenCom](https://www.pencom.gov.ng/wp-content/uploads/2023/01/18-DECEMBER-2023.pdf#page=7). | Tra cứu đăng ký và đơn đang chờ theo lãnh thổ, nhóm hàng hóa và dịch vụ. Chưa xác minh quyền đối với tên. |
| `Resources/branding/workbench.png`, `introduction.png`, `launcher/Lamynus.ico` | [Ghi chú tài sản](../../Resources/branding/README.md) nêu hai PNG do chủ dự án cung cấp, ICO chuyển từ PNG. Đã bỏ hình số 9 trên README. Tệp gốc còn nguyên. | Xác nhận tác giả, quyền sửa và phân phối trước khi dùng lại. Chọn biểu trưng mới cho Lamynus. |
| `crates/lamynus-app/src/startup.rs` và `window_identity_guard.rs` | Chú thích ghi có chuyển thể từ QymCAD. [Hồ sơ đối chiếu](../../implementation/design/M01/LAMYNUS-L3-01-01-001/source_crosswalk.json) ghi không sao chép mã. [Hồ sơ nguồn](../../native/provenance.json) ghi không liên kết khi chạy. | So sánh với nguồn gốc tại phiên bản `746a17f1`. Hai mô tả trên chưa đủ để kết luận về phạm vi sử dụng hoặc nghĩa vụ giấy phép. |
| Mã và thư viện phân phối | [Quyết định trước đây](../../implementation/design/M00/G00-06/PRODUCT-LICENSE-DECISION.md) và `Cargo.toml` ghi LGPL-2.1-or-later. Giữ nguyên LICENSE và thông báo của bên thứ ba. | Kiểm lại các thành phần thực tế và tài liệu đi kèm từng gói Lamynus. Chưa xác nhận tuân thủ pháp lý cho bản phát hành mới. |
