# Freeform Knot

Biến một hoặc nhiều đường cong giao nhau thành nút dây đan trên/dưới.

- **Mã lệnh:** `BuilderFreeFormKnot`
- **Vị trí:** menu Builder, ô số 10
- **Icon:** `Resources/icons/builder-minimal/BuilderFreeFormKnot.svg`
- **Gọi bằng dòng lệnh:** `BuilderFreeFormKnot`, `FreeformKnot`, `FreeformKnotBuilder`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn các đường cong giao nhau (vẽ ở Top).
2. Chỉnh rộng, dày, chiều cao vượt, giữ hoặc xoá đường gốc.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Width=` | Rộng dây | 1 | 0.1 … 10 |
| `Height=` | Dày dây | 0.8 | 0.1 … 10 |
| `ProfileHeightAtKnot=` | Dày tại giao điểm | 0.8 | 0.1 … 10 |
| `ProfileSpacing=` | Bước lấy mẫu | 0.35 | 0.08 … 2 |
| `PassHeight=` | Cao vượt | 1 | 0 … 10 |
| `NurbsProfile=` | Tiết diện bo mịn | No |  |
| `KeepCurve=` | Giữ đường gốc | Yes |  |
| `CrossSegments=` | Nhóm đan chéo | all |  |
| `LoopXSegments=` | Nhóm vòng X |  |  |
| `LoopYSegments=` | Nhóm vòng Y |  |  |
| `ShowSplit=` | Hiện điểm cắt | Yes |  |
