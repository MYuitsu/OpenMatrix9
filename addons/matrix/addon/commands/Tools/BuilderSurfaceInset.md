# Surface Inset

Dựng thành lõm NURBS từ đường kín trên mặt.

- **Mã lệnh:** `BuilderSurfaceInset`
- **Vị trí:** menu Tools, ô số 26
- **Icon:** `Resources/icons/tools-minimal/BuilderSurfaceInset.svg`
- **Gọi bằng dòng lệnh:** `BuilderSurfaceInset`, `SurfaceInset`, `gvInset`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn mặt, chỉnh góc và chiều dài thành.
2. Nếu bật Direction, bấm hai điểm chỉ hướng nghiêng.
3. Chọn đường kín trên mặt và nhấn Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Length=` | Chiều dài thành (mm) | 0.5 | 0.01 … 20 |
| `Inset=` | Thụt vào | 0 | -5 … 5 |
| `Mode=` | Kiểu tạo lõm | surface | surface, pocket |
| `Angle=` | Góc nghiêng thành | 0 | -85 … 85 |
| `Tolerance=` | Dung sai (mm) | 0.01 | 0.01 … 0.1 |
| `Splits=` | Số đoạn | 64 | 8 … 512 |
| `Surface=` | Cách dựng mặt | sweep | sweep, loft |
| `Direction=` | Chọn hướng nghiêng bằng hai điểm | No |  |
