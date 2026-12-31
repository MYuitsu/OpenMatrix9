# M00-L3-03-01 — đánh giá kiến trúc UI nguồn (bằng chứng)

Ngày: 2026-10-17 · Gate: **G00-03** · Harness: đọc mã nguồn trong repo (không phải code mới của M00)

Đây là **đánh giá**, không phải triển khai: mỗi kết luận dưới đây trích một file/dòng cụ thể trong
checkout, để lần sau kiểm lại không phải suy đoán.

## L4-03-01-01 — egui + eframe + wgpu/glow

| Sự thật | Bằng chứng |
| --- | --- |
| eframe pin `=0.36.2`, `default-features = false`, bật `wgpu`, `default_fonts`, `__screenshot` | `crates/lamynus-app/Cargo.toml` |
| App chọn renderer **Wgpu** tường minh | `crates/lamynus-app/src/ui.rs:2170` `renderer: eframe::Renderer::Wgpu` |
| Render state của wgpu được lấy ra để dùng | `crates/lamynus-app/src/ui.rs:2184` `.wgpu_render_state` |
| Không có pipeline/mesh/shader tự viết | quét `wgpu|RenderPass|create_pipeline|vertex_buffer|wgsl` trong `crates/lamynus-app` và `crates/lamynus-scene`: **0** kết quả (chỉ có chuỗi lỗi `"wgpu: no adapter"` trong test `startup.rs`) |
| **glow không có mặt** | `default-features = false` + chỉ bật `wgpu`; không có `glow` trong manifest |

**Kết luận:** egui + eframe + wgpu **dùng được** (đã chạy), nhưng hiện **chưa có đường render 3D riêng**:
viewport đang vẽ bằng painter của egui, chưa có pass wgpu/GPU buffer cho B-Rep. **glow không phải
fallback khả dụng** trong cấu hình hiện tại — nếu cần fallback phải bật feature hoặc hạ xuống software
adapter của wgpu.

## L4-03-01-02 — 4 viewport và chia sẻ scene

| Sự thật | Bằng chứng |
| --- | --- |
| Dock layout có 4 viewport với công thức rõ ràng: rail trái/phải 300, gap 2 → mỗi viewport `(W−602)/2` | `crates/lamynus-app/src/dock_layout.rs:91-93` |
| Rail trái có miền `240..=460` (assert compile-time `LEFT_RAIL_MAX == 460`) | `dock_layout.rs:41,46,1155` |
| Mỗi view có `ViewState` riêng, gom theo `ViewId` | `ui.rs:326` `viewport_views: Option<BTreeMap<ViewId, ViewState>>` |
| Camera tách khỏi scene: `Viewport`, `Camera`, `Projection` (Ortho/Perspective) | `crates/lamynus-scene/src/camera.rs:41,62` |
| Scene **một** store chia sẻ: `Scene::capture`, `revalidate`, `pick`, cache | `crates/lamynus-scene/src/scene.rs:112,727,805` |
| Có audit riêng cho viewport | `crates/lamynus-app/src/viewport_audit.rs` |

**Kết luận:** mô hình "một scene + nhiều camera/viewport" **đã có** và hợp lý cho 4 view. Điều còn thiếu
là đường render GPU cho từng view (xem L4-03-01-01): hiện scene là dữ liệu CPU (`SceneObject`, pick
geometry, cache) chứ chưa phải buffer GPU.

## L4-03-01-03 — docking và command-driven UI

| Sự thật | Bằng chứng |
| --- | --- |
| Dock layout **tự viết** (không dùng crate docking ngoài): `DockLayout`, `PanelId`, `Regions`, `SectionId`, `FloatRect` | `crates/lamynus-app/src/dock_layout.rs` |
| Vùng workbench tách riêng (menu/rails/canvas) | `crates/lamynus-app/src/workbench_regions.rs` (44 KB) |
| Thao tác panel có module riêng | `crates/lamynus-app/src/panel_ops.rs` (37 KB) |
| Sự kiện lệnh **thuần**, không phụ thuộc egui | `command_events.rs:8` — "Pure: no document, no session, no egui" |
| Option của lệnh được parse theo schema | `option_parser.rs` + `lamynus-core::command_schema` |
| Icon lấy từ SVG, cache texture egui | `icons.rs:343,349,362` |
| Menu lệnh có view menu riêng | `viewport_menu.rs` |

**Kết luận:** mô hình **command-driven** đúng hướng: sự kiện lệnh tách khỏi UI, option có schema, panel
thao tác qua module riêng. Docking tự viết là lựa chọn có chủ ý (kiểm soát layout Matrix9), đổi lại phải
tự nuôi code layout.

## Tổng hợp cho gate

- **VIABLE** cho hướng egui + eframe + wgpu: đã chạy, có 4 viewport, scene chia sẻ, command-driven.
- **Hai thiếu hụt phải ghi vào M01**: (1) đường render 3D GPU (pipeline + buffer + tessellation từ OCCT)
  chưa có; (2) không có fallback glow — nếu cần phải là software adapter của wgpu hoặc bật `glow`.
- Gate không tự tạo code sản phẩm: đánh giá này chỉ đọc mã có sẵn; phần triển khai thuộc **M01-L2-01-06**.
