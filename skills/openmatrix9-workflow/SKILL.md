---
name: openmatrix9-workflow
description: Use when starting or resuming OpenMatrix9 work, checking implementation progress, or choosing which Matrix9 reference documents to read next.
---

# OpenMatrix9 routing

Áp dụng [nguyên tắc làm việc của bộ skill OpenMatrix9](references/nguyen-tac-lam-viec.md).

Đọc [đích milestone và giao diện Matrix9](references/milestones-target.md) trước lựa chọn kiến trúc, spec hoặc runtime. Nguồn nền tảng `OM9_Milestones/M01 - CAD Shell, Viewport`; QymCAD chỉ cho code mẫu/routine, giao diện giữ Matrix9 như mô tả hiện tại.

## Ưu tiên ngôn ngữ

Rust là ưu tiên số 1 cho code OpenMatrix9 mới và chuyển code hiện hữu. Trước khi chọn ngôn ngữ hoặc thiết kế FFI/worker, đọc [Rust trước, native bridge tối thiểu](references/rust-first.md). Safe Rust sở hữu logic và dữ liệu độc lập; C++ dùng cho API native bắt buộc, Python cho test/tool khi cần, không bootstrap FreeCAD trong target. Không coi native FFI là memory-safe hoặc cập nhật skill là đã hoàn tất migration.

## Chọn skill theo công việc

Chạy từ thư mục gốc của checkout đang làm. Chọn một tuyến trong bảng rồi mở các tệp ở `read_now`. Ví dụ:

```powershell
rtk proxy python skills/openmatrix9-workflow/scripts/reference_index.py --project-root . route feature-port
```

| Tuyến | Kết quả cần bàn giao | Skill |
|---|---|---|
| `inventory` | Đối chiếu tiến độ với bằng chứng | [workflow](SKILL.md) |
| `command-selection` | Dựng trang sức, chọn lệnh qua MCP | [chọn lệnh](../openmatrix9-command-selection/SKILL.md) |
| `ring-from-image` | Nhẫn theo ảnh hoặc phiếu đá | [nhẫn từ ảnh](../openmatrix9-ring-from-image/SKILL.md) |
| `rings` | Nhẫn trơn, nhẫn cặp, solitaire, halo, eternity, signet | [Ni, thân, vai, ổ và đổi cỡ](../openmatrix9-rings/SKILL.md) |
| `earrings` | Bông tai, bông tay, hoa tai, khuyên nụ, khoen, bông thả | [Chốt, khóa, hai bên và số đá mỗi chiếc](../openmatrix9-earrings/SKILL.md) |
| `bracelets` | Vòng tay, ximen, cuff, lắc tay, lắc chân, tennis | [Lòng, khe mở, bản lề và chiều dài](../openmatrix9-bracelets/SKILL.md) |
| `pendants` | Mặt dây, mề đay, mặt chữ, charm | [Lỗ chữ, hướng treo và khoen luồn dây](../openmatrix9-pendants/SKILL.md) |
| `chains` | Dây chuyền, chuỗi hạt, kiềng cổ, dây xoắn, mắt xích | [Bước mắt, nhịp lặp, khóa và chiều dài hữu dụng](../openmatrix9-chains/SKILL.md) |
| `accessories` | Trâm cài áo, khuy măng sét, trâm tóc, vương miện, bộ trang sức | [Cơ cấu gắn, chuyển động và thống kê cả bộ](../openmatrix9-accessories/SKILL.md) |
| `standalone-foundation` / `feature-port` | Xác định owner hoặc triển khai hình học và vòng đời lệnh | [feature-port](../openmatrix9-feature-port/SKILL.md) |
| `ui-menu` / `ui-viewports` | Xử lý menu, CMD, bàn phím và viewport | [ui](../openmatrix9-ui/SKILL.md) |
| `project-manager` | Xử lý Project Manager, bản nháp Info, catalog và Job Bag | [Project Manager](../openmatrix9-ui/references/project-manager.md) |
| `ui-theme` | Sửa màu, chữ, kích thước hoặc cách trình bày bảng | [ui-theme](../openmatrix9-ui-theme/SKILL.md) |
| `icons` | Vẽ hoặc đánh giá biểu tượng SVG | [icons](../openmatrix9-icons/SKILL.md) |
| `workspace-contract` | Kiểm mặc định khởi động, grid, CMD và chế độ viewport | [workspace-contract](../openmatrix9-workspace-contract/SKILL.md) |
| `layers-contract` | Sửa ẩn, khóa, gán đối tượng và layer hiện hành | [layers-contract](../openmatrix9-layers-contract/SKILL.md) |
| `plugin-port` | Chuyển một plugin Rhino sang SDK OM9 | [plugin-port](../openmatrix9-plugin-port/SKILL.md) |
| `headless-testing` | Kiểm sự kiện, trạng thái hoặc ảnh offscreen | [headless-testing](../openmatrix9-headless-testing/SKILL.md) |
| `native-mapping` | Truy một hành vi gốc đến event, procedure hoặc địa chỉ | [native-mapping](../openmatrix9-native-mapping/SKILL.md) |
| `build-validation` | Build, kiểm ABI, chạy thử và nghiệm thu đúng target | [build-validation](../openmatrix9-build-validation/SKILL.md) |

Khi tiếp tục một việc cụ thể, tìm tên lệnh, ID milestone hoặc tên bản ghi trong `docs/openmatrix9-progress.json` rồi đối chiếu bằng chứng của mục đó. Lệnh `status` xuất toàn bộ ledger khi cần xem đầy đủ.

Khi kiểm tra hoặc sửa lệnh CAD, kể cả tối ưu mesh, áp dụng [hợp đồng nguồn và viewport](references/source-and-viewport-contract.md) và cập nhật dòng của lệnh trong `docs/validation/command-source-viewport-checklist.md`. Tái dùng phần đã đúng, kiểm nguồn, preview, binding và commit/Undo trên phần chịu ảnh hưởng. Với yêu cầu chỉ đọc hoặc chỉ chạy test, ghi phần còn thiếu trong phạm vi đó.

Khi ổ workspace hoặc target thiếu chỗ, dùng [quy trình xử lý ổ đầy](../openmatrix9-build-validation/SKILL.md#xử-lý-ổ-đầy).

Read `read_now` in order; read conditional files only for the stated task. Feature lookup: `search "Picking Selection" --domain M02`, then `feature OM9-L2-01-07`. Load one spec, not the complete catalog or Ghidra export.

Reconcile `docs/openmatrix9-progress.json` with code and tests. Record completed evidence, uncertainty, next document and next action using [progress.md](references/progress.md). After implementation and checks, follow its required milestone/checklist and README synchronization before reporting completion. Plan checkboxes, source presence and catalog `implementation_status` cannot establish completion.

Source conflicts or missing manuals: consult [source-policy.md](references/source-policy.md). Continue independent authorized work; report only the evidence gap affecting the selected task.

Khi làm launcher, cập nhật Windows hoặc thao tác tài liệu trong cửa sổ OM9 qua MCP, đọc đúng mục [launcher và cửa sổ có cầu nối](references/launcher-and-live-window.md).

## Cập nhật nghiệp vụ sau khi code

Trong mục tiêu Solid hiện tại, người dùng đã yêu cầu ngày 2026-10-28 tự động cập nhật skill sau khi triển khai và kiểm thử, không hỏi từng quy tắc. Chỉ ghi phạm vi đã kiểm thử, nêu rõ suy luận OM9 và bằng chứng gốc còn thiếu; đồng bộ bản nguồn và bản cài đặt. Chỉ áp dụng chỉ dẫn này cho mục tiêu Solid hiện tại.

Sau khi hoàn tất code và kiểm tra, nếu có đổi nghiệp vụ, hỏi người dùng có cập nhật nghiệp vụ đó vào skill không. Chỉ ghi quy tắc mới khi có đồng ý; nếu người dùng đã yêu cầu cập nhật skill cho chính thay đổi này thì không hỏi lại. Áp dụng [quy tắc xác nhận cập nhật nghiệp vụ](references/business-rule-updates.md) để phân biệt nghiệp vụ mới với sửa kỹ thuật, chuẩn bị đề xuất cụ thể và đồng bộ skill sau khi được đồng ý.
