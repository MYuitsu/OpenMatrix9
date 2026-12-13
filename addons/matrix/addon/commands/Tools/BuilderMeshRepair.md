# Mesh Repair

Sửa lưới & gộp nhiều khối rời (chấu, ổ đá, đai) thành 1 khối kín bằng Voxel/SDF đa luồng.

- **Mã lệnh:** `BuilderMeshRepair`
- **Vị trí:** menu Tools, ô số 19
- **Icon:** `Resources/icons/tools-minimal/BuilderMeshRepair.svg`
- **Gọi bằng dòng lệnh:** `BuilderMeshRepair`, `MeshRepair`, `gvMeshRepair`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn một hoặc nhiều khối/lưới.
2. Chọn chế độ & độ phân giải.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ | auto | auto, voxel_union, clean_each |
| `Preset=` | Chất lượng gộp | standard | fast, standard, fine, custom |
| `Resolution=` | Độ phân giải (mm) | 0.08 | 0.03 … 0.5 |
| `SmoothIters=` | Làm mượt bề mặt | 1 | 0 … 5 |
| `Simplify=` | Giữ lại lưới (%) | 100 | 10 … 100 |
| `Tolerance=` | Dung sai hàn | 0.001 | 0 … 1 |
| `DeleteInput=` | Xoá vật gốc | Yes |  |
