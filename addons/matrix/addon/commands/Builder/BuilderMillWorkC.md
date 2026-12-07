# Mill Work Across

Dao cắt khía ngang dọc đường cong (knurl).

- **Mã lệnh:** `BuilderMillWorkC`
- **Vị trí:** menu Builder, ô số 16
- **Icon:** `Resources/icons/builder-minimal/BuilderMillWorkC.svg`
- **Gọi bằng dòng lệnh:** `BuilderMillWorkC`, `MillWorkC`, `ToolpathBuilderC`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đường cong.
2. Chỉnh cỡ, dài khía, khoảng cách, sâu.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ | cutter | cutter, toolpath |
| `Size=` | Cỡ | 0.5 | 0.05 … 5 |
| `Length=` | Dài khía ngang | 1.5 | 0.1 … 10 |
| `Spacing=` | Khoảng cách | 0.1 | 0 … 5 |
| `Depth=` | Sâu | 0.25 | 0 … 5 |
| `ToolDiameter=` | Đường kính dao | 1 | 0.1 … 10 |
| `Stepdown=` | Bước cắt Z | 0.25 | 0.02 … 2 |
| `SafeZ=` | Z an toàn | 5 | 0.2 … 30 |
| `RotaryAxis=` | Trục xoay C | No |  |
