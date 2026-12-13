# Ring Resizer

Tạo các cỡ nhẫn khác từ nhẫn đã làm (giữ độ dày bản).

- **Mã lệnh:** `BuilderResize`
- **Vị trí:** menu Tools, ô số 7
- **Icon:** `Resources/icons/tools-minimal/BuilderResize.svg`
- **Gọi bằng dòng lệnh:** `BuilderResize`, `RingResizer`, `Resize`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn nhẫn (không chọn đá).
2. Gõ cỡ gốc và danh sách cỡ mới.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SizeSystem=` | Hệ cỡ | us | us, iso, vnm, diameter |
| `RingSize=` | Cỡ gốc | 7 | 0 … 80 |
| `Sizes=` | Các cỡ mới (vd. 6, 8) | 6, 8 |  |
| `Spacing=` | Khoảng cách các nhẫn | 30 | 0 … 200 |
| `ProtectHead=` | Bảo vệ chấu / đầu nhẫn | Yes |  |
| `Symmetrical=` | Đối xứng Trái/Phải | Yes |  |
| `LeftAngle=` | Góc bảo vệ trái | 35 | 0 … 120 |
| `RightAngle=` | Góc bảo vệ phải | 35 | 0 … 120 |
| `TransitionAngle=` | Vùng chuyển mượt | 25 | 5 … 60 |
| `KeepOriginal=` | Giữ nhẫn gốc | Yes |  |
