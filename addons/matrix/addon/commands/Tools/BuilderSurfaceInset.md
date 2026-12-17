# Surface Inset

Dựng thành lõm NURBS từ đường kín trên mặt.

- **Mã lệnh:** `BuilderSurfaceInset`
- **Vị trí:** menu Tools, ô số 26
- **Icon:** `Resources/icons/tools-minimal/BuilderSurfaceInset.svg`
- **Gọi bằng dòng lệnh:** `BuilderSurfaceInset`, `SurfaceInset`, `gvInset`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn vật và đường cong kín trên mặt.
2. Chỉnh góc, chiều dài thành và hướng.
3. Enter.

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
| `Direction=` | Đảo hướng góc nghiêng | No |  |
