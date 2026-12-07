# Mill Work

Dao cắt trang trí dọc đường cong: hạt (milgrain) hoặc rãnh V.

- **Mã lệnh:** `BuilderMillWork`
- **Vị trí:** menu Builder, ô số 14
- **Icon:** `Resources/icons/builder-minimal/BuilderMillWork.svg`
- **Gọi bằng dòng lệnh:** `BuilderMillWork`, `MillWork`, `ToolpathBuilder`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đường cong.
2. Chỉnh kiểu, cỡ, khoảng cách, sâu hoặc kéo tay nắm.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ | cutter | cutter, toolpath |
| `Shape=` | Kiểu | bead | bead, v |
| `Size=` | Cỡ | 0.5 | 0.05 … 5 |
| `Spacing=` | Khoảng cách | 0.1 | 0 … 5 |
| `Depth=` | Sâu | 0.25 | 0 … 5 |
| `ToolDiameter=` | Đường kính dao | 1 | 0.1 … 10 |
| `Stepdown=` | Bước cắt Z | 0.25 | 0.02 … 2 |
| `SafeZ=` | Z an toàn | 5 | 0.2 … 30 |
| `RotaryAxis=` | Trục xoay C | No |  |
