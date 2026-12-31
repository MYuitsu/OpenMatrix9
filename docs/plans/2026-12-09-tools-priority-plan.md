# Kế hoạch ưu tiên hoàn thiện Menu Tools (2026-12-09)

Tổng hợp từ kết quả kiểm thử thực tế ngày 2026-12-09 và quyết định ưu tiên đã chốt với người dùng.

## Đợt 1 — 4 mục `QUAN TRỌNG***` (triển khai tuần tự)

1. **Metal Weights (`BuilderMetalWeights` / `LAMYNUS-TOOLS-006`)**
   - Tách khỏi cột `BUILDERS` hẹp thành **bảng nổi / dockable riêng** dễ đọc, có bảng đối chiếu nhiều loại kim loại song song (`g`, `dwt`, và đơn vị kim hoàn Việt Nam `chỉ` / `phân`, `± g`), tổng thể tích (`mm³`, `cm³`), sao chép kết quả.
   - Hỗ trợ đo trên file `.3dm` thực tế: `Geometry::Brep` (canonical), `Geometry::NativeBrep` (từ tệp `.3dm`), và `Geometry::Mesh` kín (hàn seam UV/normal khi kiểm tra watertight), đồng thời giữ nguyên từ chối vật hở.
   - Thêm nút lọc nhanh **"Chỉ lấy kim loại" / "Metal Only"** để tự bỏ qua đá quý (`lamynus.gem`) và đường cong trong file trang sức thực tế.
2. **Ring Resizer (`BuilderResize`)**
   - Bổ sung vùng bảo vệ đầu nhẫn / ổ chấu theo góc Trái / Phải để giữ nguyên hình dáng đá & chấu phức tạp khi co giãn thân đai.
   - Hỗ trợ đọc Ring Rail gốc, dữ liệu `.3dm` B-Rep/mesh thực tế, xem trước nhiều cỡ và xuất/lưu nhanh.
3. **Mesh Repair (`BuilderMeshRepair`)**
   - Thêm tính năng **gộp nhiều khối rời** (thân nhẫn + nhiều chấu/ổ phức tạp) thành **1 khối kín duy nhất (watertight)** bằng thuật toán Voxel/SDF đa luồng thuần Rust có thanh chỉnh độ phân giải (`mm`), chạy nền (background worker) có tiến độ và nút Hủy để không treo phần mềm trên file nặng.
   - Bổ sung phương án giảm tải/tối ưu lưới chấu phức tạp.
4. **3D Printer (`Builder3dPrinting`)**
   - Dựng bảng panel riêng kết hợp quy trình Matrix 9 (Support Base, Support Ring, Cylinder / Tapered / Blend supports, phân tích vùng overhang) và phong cách **BelSupport** (tự động dò đảo/góc treo để **tự động cắm support**, thêm/sửa/xoá từng trụ trên viewport).
   - Tích hợp sẵn nút kiểm tra & tự sửa lỗi file trước khi xuất STL.

## Đợt 2 — Nhóm Rail / Profile & Surface Pullback

- **Profile Placer (`BuilderProfilePlacer`) & Outside Ring Rail (`BuilderOutsideRingRail`)**: Mở rộng thư viện profile đa dụng và thêm Viewport Control Handles (VCH) cho phép chỉnh trực tiếp trên viewport thay vì chỉ qua panel.
- **Custom Rail (`BuilderCustomRail`, `BuilderCustomRailAdvanced`)**: Hoàn thiện đúng luồng & panel riêng theo Matrix 9.
- **Four Rail Profile (`BuilderFourProfile`)**: Nối thư viện profile, handles và tạo Sweep 4 chuẩn theo Matrix 9.
- **Surface Pullback (`BuilderSurfacePullback`)**: Hoàn thiện Drop Depth / Bevel / Insert / Cap theo Matrix 9.
- **Center Line & Object Checker**: Đã ổn định; kiểm thử chéo trên bộ file `.3dm` thực tế.

## Đợt 3 — Thư viện & Thu gọn Menu Tools

- **BermarkLibrary & StullerFindingsLibrary**: Tìm kiếm các thư viện mẫu Matrix 9 cục bộ có sẵn trên máy người dùng và xây bộ chuyển đổi sang định dạng LAMYNUS (chỉ dùng cục bộ/gitignored, không đưa tài sản thương mại vào repo mã nguồn mở), đồng thời hỗ trợ gắn liên kết thư viện cộng đồng mã nguồn mở.
- **Thu gọn 15 lệnh ít dùng trong menu Tools**: Gom `gvSmartTarget`, `gvSmartTargetAdd`, `gvSmartTargetOnCrvEnd`, `gvSmartBlend`, `gvSmartMSR`, `gvJoinHistory`, `BuilderBooleanBuilder`, `BuilderMesh`, `BuilderMeshReducer`, `BuilderSurfaceInset`, `BuilderProfile`, `BuilderProfileMerge`, `BuilderProfileEndCap`, `BuilderObjectOnCrv`, `BuilderCurveTransformTool` vào nhóm gấp **"Mở rộng / More Tools"** ở cuối menu Tools (giữ nguyên toàn bộ ID lệnh và tên gõ CMD).
