# Loft

Mặt qua các đường tiết diện theo thứ tự.

- **Mã lệnh:** `SurfaceLoft`
- **Vị trí:** menu Surface, ô số 9
- **Icon:** `Resources/icons/surface-minimal/SurfaceLoft.svg`
- **Gọi bằng dòng lệnh:** `SurfaceLoft`, `Loft`
- **Cách chạy:** nhấn Enter hoặc nhấp phải trong vùng vẽ để gửi giá trị hay xác nhận bước hiện tại. Esc để huỷ. [Chuột và phím tắt](../../surface-input.md)

## Cách dùng

1. Chọn các tiết diện theo thứ tự.
2. Style=Normal/Loose/Straight.
3. Enter.

## Tuỳ chọn (lệnh phụ)

- Closed: khép kín.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Style=` | Kiểu loft | normal | normal, loose, tight, straight, uniform |
| `SplitAtTangents=` | Tách mặt tại chỗ gãy (Loft) | No |  |
| `Closed=` | Khép kín | No |  |
| `Seams=` | Đường nối | automatic | automatic, natural |
| `Simplify=` | Đơn giản hóa | none | none, rebuild, refit |
| `RebuildPoints=` | Số điểm dựng lại | 10 | 4 … 1000 |
| `RefitTolerance=` | Dung sai khớp lại (mm) | 0.01 | 0.0001 … 10 |
