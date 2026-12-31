# Bộ skill Lamynus

Ngày 31-12-2026, người dùng duyệt quy tắc menu trái trong [lamynus-ui](../skills/lamynus-ui/SKILL.md). Giữ File–Reset ở đầu, tiếp theo là Lịch sử, Display, Snaps, Info & Settings. Đặt 12 nhóm dọc cạnh lưới 5 × 4, bên dưới là hai hàng đủ chiều ngang gồm 11 lệnh nhanh và F6 ngay trên Layers. Hai phần thuộc Main Menu và cùng thu gọn.

Giữ tối đa chín lệnh gần nhất cùng Undo và Redo trên một hàng để lưới không dịch chuyển. Ở thanh trái đủ rộng, đặt hai ô chọn độ chi tiết và chế độ hiển thị ngay trên tiêu đề Display.

Ngày 31-12-2026, cả 19 skill chuyển sang tiền tố `lamynus-`. Bắt đầu ở [lamynus-workflow](../skills/lamynus-workflow/SKILL.md). [Bảng định tuyến](../skills/lamynus-workflow/references/stages.json) giữ 22 lựa chọn công việc. Nhật ký kỹ thuật tiếp tục dùng [tệp tiến độ hiện có](lamynus-progress.json).

Ngày 30-12-2026, người dùng duyệt [quy tắc xoay viewport và False Object](../skills/lamynus-workspace-contract/references/grid-and-viewports.md#xoay-viewport-và-false-object). Khi xoay, giữ độ phân giải gốc và MSAA 4×, ưu tiên 60 FPS. Mỗi ô nhìn có chế độ độc lập. False Object dùng đỏ cho mặt rời hoặc khối hở, xanh ngọc cho khối kín và vàng hổ phách khi chưa xác định. [Kiểm chứng](validation/2026-12-29-viewport-motion-materials.md)

Ngày 27-12-2026, người dùng duyệt quy tắc [By sets, By UV và By material](../skills/lamynus-feature-port/SKILL.md). By sets giữ ranh giới nhóm cũ và tách các phần rời. By UV so sánh cả hai đầu cạnh chung với dung sai 0,000001 mỗi trục. By material dùng mã vật liệu. Face slots gán riêng cho mặt đang hiện trong Sculpt, giữ nguyên hiển thị CAD. Lưới thiếu dữ liệu được bỏ qua. Giữ nguyên Mask, nhóm ẩn và một Undo chung khi có thay đổi. [Kiểm chứng](validation/2026-12-26-sculpt-face-set-boundaries.md)

Ngày 26-12-2026, người dùng duyệt quy tắc [Auto split](../skills/lamynus-feature-port/SKILL.md). By islands nối mặt qua cạnh chung. By angle chỉ nối qua cạnh có đúng hai mặt với góc giữa các pháp tuyến không vượt ngưỡng, mặc định 30°. Giữ nguyên Mask và nhóm ẩn. Mỗi vùng có mã riêng trên các lưới đích. Group dùng một Undo chung, không thêm Undo nếu mã không đổi. [Kiểm chứng](validation/2026-12-26-sculpt-initialize-face-sets.md).

Ngày 26-12-2026, người dùng duyệt quy tắc [Tạo Face Sets](../skills/lamynus-feature-port/SKILL.md). From mask chọn mặt chưa ẩn có Mask trung bình trên các đỉnh đạt ngưỡng, mặc định 50%. From visible gộp mọi mặt chưa ẩn, kể cả mặt phía sau. Giữ nguyên trọng số Mask và nhóm ẩn. Group dùng một mã mới và một Undo chung. [Kiểm chứng](validation/2026-12-26-sculpt-create-face-sets.md).

Ngày 26-12-2026, người dùng duyệt quy tắc [Visibility của Face Sets](../skills/lamynus-feature-port/SKILL.md). Visibility chỉ ẩn mặt trong Sculpt. Cọ và phép chọn bỏ qua mặt ẩn, giữ cố định cả đỉnh chung với phần ẩn. Show all khôi phục các nhóm trên lưới đích. Group áp dụng theo mã tương ứng, mỗi thay đổi tạo một Undo chung. Tệp .lamynus lưu trạng thái ẩn, CAD vẫn hiển thị đầy đủ. [Kiểm chứng Visibility](validation/2026-12-26-sculpt-face-visibility.md).

Ngày 26-12-2026, người dùng duyệt quy tắc [Face Set Paint](../skills/lamynus-feature-port/SKILL.md). Face Set Paint lưu mã theo mặt gốc ở cấp lưới cố định cao nhất. New tạo một mã chung cho mỗi nét, Extend lấy mã ở mặt bắt đầu. Màu hiển thị không đổi vật liệu. Mask borders thay Mask bằng biên giữa các mã khác nhau. Mỗi nét có thay đổi tạo một Undo chung. [Kiểm chứng Face Set Paint](validation/2026-12-26-sculpt-face-sets.md).

Ngày 26-12-2026, người dùng duyệt quy tắc [Sculpt Mask](../skills/lamynus-feature-port/SKILL.md). Mask lưu riêng trên từng đỉnh ở cấp lưới cố định cao nhất. Ẩn lớp phủ vẫn giữ bảo vệ. Mỗi nét hay bộ lọc có thay đổi tạo một Undo chung. Xóa Mask trước khi đổi cấp hoặc cấu trúc lưới. [Kiểm chứng Mask](validation/2026-12-26-sculpt-mask.md).

Ngày 24-12-2026, người dùng duyệt quy tắc [Sculpt theo nhóm và chuyển đổi](../skills/lamynus-feature-port/SKILL.md) của Lamynus. Pick another mesh chỉ đổi đích. Group chỉ sửa lưới tương thích, mỗi nét có một Undo chung. Sync mặc định theo tỷ lệ. Grid to NURBS mặc định 0,01 mm, chỉ tạo bản sao khi đạt dung sai và giữ nguyên hình học nguồn. [Kiểm chứng Sculpt](validation/2026-12-24-sculpt-library-and-grid.md).

Nguồn skill được quản lý trong `skills/` của repository. Bản dùng cho Codex được cài vào `C:/Users/nguye/.codex/skills/`. Specs đích ở `Lamynus_Milestones/M01 - CAD Shell, Viewport/`; tài liệu gốc/private registry được giữ nguyên, đọc theo nhu cầu thay vì sao chép tất cả vào từng skill.

Chỉ đạo người dùng 2026-11-16: khi kiểm tra/triển khai/sửa từng lệnh CAD,
[hợp đồng nguồn–viewport](../skills/lamynus-workflow/references/source-and-viewport-contract.md)
yêu cầu rà phần nguồn chính xác, representation riêng, preview nhẹ trước exact
khi có chờ và commit/Undo. Tái dùng phần đã có; bổ sung phần thiếu của lệnh
đang được giao, trừ yêu cầu chỉ đọc/chỉ chạy test. Cập nhật một
[danh sách theo lệnh](validation/command-source-viewport-checklist.md), tách
code có sẵn khỏi nghiệm thu runtime. Cập nhật skill không tự triển khai toàn
bộ danh mục. Các entrypoint workflow/feature/UI/workspace/build/headless cùng
dẫn về quy tắc chung này.

| Khi làm việc này | Skill | Tài liệu được chọn |
|---|---|---|
| Bắt đầu, tiếp tục, hỏi đã làm tới đâu | `lamynus-workflow` | Ledger tiến độ, bằng chứng code/test, bản đồ giai đoạn |
| Chọn lệnh dựng trang sức trong Lamynus hoặc qua MCP, giữ đường dựng và khả năng chỉnh sửa | [`lamynus-command-selection`](../skills/lamynus-command-selection/SKILL.md) | [Chọn lệnh theo chi tiết](../skills/lamynus-command-selection/references/selection.md) và [kiểm kiểu hình học sau khi dựng](../skills/lamynus-command-selection/references/runtime.md) |
| Nhẫn trơn, nhẫn cặp, solitaire, halo, eternity, signet | [`lamynus-rings`](../skills/lamynus-rings/SKILL.md) | Ni, thân, vai, ổ và đổi cỡ |
| Bông tai, bông tay, hoa tai, khuyên nụ, khoen, bông thả | [`lamynus-earrings`](../skills/lamynus-earrings/SKILL.md) | Chốt, khóa, hai bên và số đá mỗi chiếc |
| Vòng tay, ximen, cuff, lắc tay, lắc chân, tennis | [`lamynus-bracelets`](../skills/lamynus-bracelets/SKILL.md) | Lòng, khe mở, bản lề và chiều dài |
| Mặt dây, mề đay, mặt chữ, charm | [`lamynus-pendants`](../skills/lamynus-pendants/SKILL.md) | Lỗ chữ, hướng treo và khoen luồn dây |
| Dây chuyền, chuỗi hạt, kiềng cổ, dây xoắn, mắt xích | [`lamynus-chains`](../skills/lamynus-chains/SKILL.md) | Bước mắt, nhịp lặp, khóa và chiều dài hữu dụng |
| Trâm cài áo, khuy măng sét, trâm tóc, vương miện, bộ trang sức | [`lamynus-accessories`](../skills/lamynus-accessories/SKILL.md) | Cơ cấu gắn, chuyển động và thống kê cả bộ |
| Chia đá, chọn lệnh lặp, kiểm lắp và đối chiếu hướng dẫn | [Quy trình chung](../skills/lamynus-command-selection/references/jewelry.md) | [Tra bốn manual theo trang PDF](../skills/lamynus-command-selection/references/manual-map.md) |
| Xử lý menu, F6, CMD, viewport hoặc Project Manager | `lamynus-ui` | [Tương tác UI, catalog, bản nháp Info và Job Bag](../skills/lamynus-ui/SKILL.md) |
| Vẽ hoặc sửa biểu tượng lệnh | `lamynus-icons` | Ý nghĩa lệnh, SVG tự thiết kế và khả năng nhận diện ở kích thước menu |
| Theme, popup, dock, bảng nổi và Builder | `lamynus-ui-theme` | Palette dùng chung, chữ và nút dễ đọc ở cả hai dock và dạng nổi |
| Nghiệp vụ workspace đã duyệt: grid, Command, viewport | `lamynus-workspace-contract` | Quy tắc theo nhóm workspace và ảnh Matrix do người dùng cung cấp |
| Ẩn, khóa, gán đối tượng hoặc đổi layer hiện hành | `lamynus-layers-contract` | Quy tắc Layers và trạng thái đối tượng sau thao tác |
| Một event/hàm gốc chưa rõ | `lamynus-native-mapping` | Guide đối chiếu địa chỉ, đúng procedure VB6 và đúng hàm Ghidra |
| Triển khai hoặc sửa hình học, trạng thái, Undo của một lệnh | `lamynus-feature-port` | [Bảng tra theo họ lệnh](../skills/lamynus-feature-port/SKILL.md#nghiệp-vụ-đã-duyệt-cần-đọc-theo-feature) và bản ghi milestone của lệnh |
| Build Rust Lamynus độc lập + selective native backend và nghiệm thu | `lamynus-build-validation` | Cargo/CMake/ABI, cấu hình máy hiện tại, bằng chứng runtime |
| Chuyển plugin Rhino sang SDK Lamynus | `lamynus-plugin-port` | Đối chiếu API, khả năng SDK và gói `.lamplugin` |
| Viết hoặc đánh giá test tương tác không mở cửa sổ | `lamynus-headless-testing` | Sự kiện đầu vào, trạng thái, hình học hoặc ảnh render offscreen |

Chọn skill theo kết quả cần bàn giao. Ví dụ, nếu bấm biểu tượng gọi sai lệnh, bắt đầu ở UI. Nếu biểu tượng gọi đúng lệnh nhưng khó nhận ra, bắt đầu ở icons. Với lỗi chữ khó đọc trong Layers, chọn ui-theme. Với lỗi khóa layer mà đối tượng vẫn chọn được, chọn layers-contract.

Cả 11 skill áp dụng [nguyên tắc làm việc do người dùng giao](../skills/lamynus-workflow/references/nguyen-tac-lam-viec.md).

## Cách gọi

Ví dụ yêu cầu trong Codex:

- “Dùng `$lamynus-workflow` xem đã làm tới đâu và tiếp tục menu.”
- “Dùng `$lamynus-ui` làm tiếp MAIN MENU theo ảnh và INI.”
- “Dùng `$lamynus-native-mapping` tìm hành vi `frmMaster.tmrProfileBrowser_Timer` để chuyển sang Rust.”
- “Dùng `$lamynus-feature-port` chuẩn hóa `LAMYNUS-L2-01-07` trước khi triển khai.”

Các description cũng hỗ trợ chọn skill tự động. Nếu catalog của phiên hiện tại chưa cập nhật, đọc trực tiếp `skills/<tên>/SKILL.md` trong repository; không cần chờ để sử dụng tài liệu.

## Tra cứu và tiếp tục

Chạy ở thư mục Lamynus:

```powershell
rtk proxy python skills/lamynus-workflow/scripts/reference_index.py --project-root . status
rtk proxy python skills/lamynus-workflow/scripts/reference_index.py --project-root . route ui-menu
rtk proxy python skills/lamynus-workflow/scripts/reference_index.py --project-root . search "Picking Selection"
rtk proxy python skills/lamynus-workflow/scripts/reference_index.py --project-root . feature LAMYNUS-L2-01-07
rtk proxy python skills/lamynus-workflow/scripts/reference_index.py --project-root . audit
```

`route` trả về tài liệu cần đọc và tiêu chí kết thúc giai đoạn. Bảng trong [workflow](../skills/lamynus-workflow/SKILL.md) liệt kê các tên giai đoạn dùng được.

`search` chỉ trả tối đa 5 kết quả mặc định; xem `total`, tăng `--limit` và lọc `--domain` khi cần. `feature` tra exact ID và trả file JSON L1/L2/L3/L4 cùng các hướng dẫn target thực có. `audit` kiểm tra toàn bộ đường dẫn đặc tả và tài liệu định tuyến, không chứng minh code đã hoạt động.

`status` đọc [lamynus-progress.json](lamynus-progress.json), sau đó đối chiếu dấu hiệu file. Tiến độ phải được cập nhật theo code/test/runtime, không dựa vào `implementation_status` của bộ spec. Old menu/native evidence là historical. Target standalone có own Rust document/session/history/UI; selected OCCT/openNURBS adapters và Matrix9 UI theo hợp đồng, QymCAD chỉ là code mẫu/routine.

## Khi có tài liệu mới

Giữ nguyên export gốc. Chạy lại `audit`; kiểm tra catalog ID và SHA-256 của input được dùng trong từng ghi chú phân tích. Nếu cấu trúc thư mục thay đổi, cập nhật `references/stages.json` và các bảng dẫn đường bị ảnh hưởng. Chỉnh nguồn trong `skills/`, kiểm chứng, rồi đồng bộ sang thư mục skill Codex. Không sửa `FEATURES.json` để thay thế ledger tiến độ.

## Khi nghiệp vụ thay đổi

Theo yêu cầu ngày 2026-10-05, sau khi code và kiểm tra xong, nếu có thay đổi nghiệp vụ thì trình bày hành vi trước/sau và nội dung đề xuất, rồi hỏi người dùng có ghi vào skill không. Chỉ cập nhật khi được đồng ý; yêu cầu cập nhật skill đã được người dùng nêu rõ cho cùng thay đổi không cần hỏi lại. Sửa kỹ thuật không đổi nghiệp vụ không cần câu hỏi này. Các skill áp dụng [quy tắc chung](../skills/lamynus-workflow/references/business-rule-updates.md).

Ngày 2026-10-06, người dùng duyệt lưu grid/Command/viewport vào skill nhóm mới `lamynus-workspace-contract`, kèm bốn ảnh tham chiếu và bản cài Codex.

Ngày2026-10-09, theo yêu cầu rõ của người dùng,7 skill Lamynus ưu tiên Safe Rust số1 cho logic/state/validation/dữ liệu/index/cache/worker; C++ giữ bridge native, Python giữ bootstrap/API/test/tool khi cần. Đọc [quy tắc chung](../skills/lamynus-workflow/references/rust-first.md) trước lựa chọn ngôn ngữ/FFI/ownership. Đã kiểm chứng17 bản hiện hữu và3 reference đồng nhất; [bằng chứng](validation/2026-10-09-rust-first-skills.md). Thiết kế/kế hoạch chuyển logic Phase2 hiện tại sang Rust đã được duyệt; việc cập nhật skill không đồng nghĩa code đã chuyển xong.

Phase2 Rust migration đã được kiểm chứng riêng bằng code/native/application gates; xem [báo cáo](validation/2026-10-09-phase2-rust-owned-core.md). Việc kiểm tra skill chỉ đánh giá policy/routing.

## Đích mặc định 2026-10-19

Ngày 2026-10-27 (bổ sung), hợp đồng [builder family](../skills/lamynus-feature-port/references/builder-family-contract.md) được sửa cho khớp hiện trạng sau khi người dùng yêu cầu: body commit là **B-Rep OCCT** sew từ đúng các section (adapter `RingFamilyBrepProducer`, mặt tam giác phẳng, sai lệch cung ≈ 5 µm) đi qua cổng chung `inspect_measures`/`inspect_geometry`; viewport handle đã có cho cả bốn mode (`diameter`/`width`/`wall` + grip riêng của mode, kéo qua `adjust_field` nên grip và panel sửa cùng một field). Bảng grip là mô tả hiện trạng, chưa được ghi thành vocabulary nghiệp vụ mới trong `L2.json`. Bản nguồn và bản cài `~/.codex/skills` đã đồng bộ. [Bằng chứng](../implementation/evidence/M04/LAMYNUS-L2-04-03/README.md).
Ngày 2026-10-27, người dùng đồng ý ghi nghiệp vụ ring builder family và builder styles vào `lamynus-feature-port`: [hợp đồng builder family](../skills/lamynus-feature-port/references/builder-family-contract.md) giữ bốn mode Eternity/Signet/Raised/Award với tag/command/mặc định, mesh solid kín từ section quay quanh trục, `MIN_WALL_MM = 0.3`, stone frames thay vì gem solid, preset `lamynus.builder_style.v1` và cập nhật history cùng owner id. Vocabulary preset riêng cho ring vẫn là câu hỏi mở, chưa đổi nghĩa file preset người dùng đã lưu. Bản nguồn và bản cài (`~/.codex/skills`) đã đồng bộ cùng nội dung, kèm `document-scene-contract.md` còn thiếu ở bản cài. [Bằng chứng](../implementation/evidence/M04/LAMYNUS-L2-04-03/README.md). Việc cập nhật skill không sửa code hay gate M04-UI.

Ngày 2026-10-27, người dùng đồng ý ghi nghiệp vụ settings parts (`LAMYNUS-L2-04-15`) vào `lamynus-feature-port`: [hợp đồng prong/metal/bead/mass](../skills/lamynus-feature-port/references/settings-prong-metal-contract.md) giữ góc 0° = ngang hàng và 90° = dọc hàng, `4 Prongs Close` sát hơn `4 Prongs 0 Degrees` mà vẫn hai prong, prong của hai anchor trùng điểm gộp thành một prong chia sẻ có `merged_prongs`, `Metal Piece` `Border=On` bám border đã commit còn `Mode=Curve` bám curve được pick trong selection, bead `Count=`/`Spacing=` loại trừ nhau, và `SettingsMass` loại cutter. Đây là hành vi Lamynus có test đo được, chưa phải Matrix gốc đã chứng minh; gate M06-UI vẫn mở. Bản nguồn và bản cài (`~/.codex/skills`) đã đồng bộ cùng nội dung. [Bằng chứng](../implementation/evidence/M06/LAMYNUS-L2-04-15-COMPLETION/README.md).

Ngày 2026-10-26, người dùng yêu cầu lưu quy tắc chống tái diễn lỗi Rectangle. `lamynus-feature-port`, `lamynus-ui` và `lamynus-build-validation` dẫn tới [hợp đồng hướng kéo/nhập điểm/preview](../skills/lamynus-feature-port/references/interactive-geometry-regressions.md): giữ dấu CPlane, một phép dựng preview/commit, nhập tọa độ CMD qua owner chung và regression bốn hướng. Bản nguồn và bản cài được cập nhật cùng nội dung bổ sung; việc cập nhật skill không sửa lỗi ứng dụng. [Bằng chứng chẩn đoán](validation/2026-10-26-rectangle-diagnosis/README.md).

Ngày 2026-11-02, người dùng yêu cầu lưu quy tắc hiển thị option vào skill: `lamynus-ui` có thêm mục "Option hiển thị theo stage", [command-option-visibility](../skills/lamynus-ui/references/command-option-visibility.md) và [command-options-by-menu](../skills/lamynus-ui/references/command-options-by-menu.md) — file tra theo đúng 12 menu (Curve, Surface, Solid, Transform, SubD, Art, Builder, Tools, Gems, Setting, Cutters, Render), 265 lệnh, mỗi lệnh có option Matrix + trạng thái verified/auto/pending + ref trang + token Lamynus hiện tại. Luật: option chỉ inline trong prompt, mode/measure hiện tại là chữ prompt, option bước sau ẩn tới khi thao tác xảy ra, mode words giữ chữ trơn còn flag/giá trị giữ `Name=Value`, Cancel là Esc, ẩn token không bỏ đường gõ tay; nguồn hành vi là các extract Matrix trong `Lamynus_Milestones/**/L3-*/reference/text`, kèm workflow lập bảng stage trước khi sửa và chính sách không tự đè contract cục bộ đã duyệt. Index/diff đi kèm: [matrix-ref-command-options](validation/matrix-ref-command-options-2026-11-02.md), [matrix-ref-option-diff](validation/matrix-ref-option-diff-2026-11-02.md). Bản nguồn và bản cài `~/.codex/skills/lamynus-ui` đã đồng bộ, hash khớp; cập nhật skill này không thay đổi code hay gate M01-UI.

Trong đợt chuyển sang milestone specs tháng 10, bộ skill có 8 mục. Đợt đó đã hợp nhất các quy tắc Launcher, Box, Sphere và ghi tiến độ từ bản cài mới hơn. [Quy tắc target chung](../skills/lamynus-workflow/references/milestones-target.md).
