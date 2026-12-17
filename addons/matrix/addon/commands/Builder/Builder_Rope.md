# Rope

Dây xoắn: nhiều sợi xoắn theo đường cong (hoặc vòng nhẫn) với kiểu bịt đầu.

- **Mã lệnh:** `Builder_Rope`
- **Vị trí:** menu Builder, ô số 8
- **Icon:** `Resources/icons/builder-minimal/Builder_Rope.svg`
- **Gọi bằng dòng lệnh:** `Builder_Rope`, `Rope`, `gvRopeBuilder`, `RopeBuilder`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đường cong, hoặc bật Ring để tạo vòng khi không có đường dẫn.
2. Chỉnh số sợi, cỡ dây, số vòng xoắn, khoảng cách sợi, kiểu đầu.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Ring=` | Tạo vòng khi thiếu đường dẫn | No |  |
| `SizeSystem=` | Hệ cỡ nhẫn | us | us, iso, diameter |
| `RingSize=` | Cỡ nhẫn | 7 | 0 … 80 |
| `Threads=` | Số sợi | 3 | 1 … 6 |
| `ThreadSize=` | Cỡ sợi | 0.6 | 0.1 … 5 |
| `Twists=` | Số vòng xoắn | 12 | 0.5 … 120 |
| `ThreadSpacing=` | Khoảng cách sợi | 0 | 0 … 5 |
| `Cap=` | Bịt đầu sợi | flat | flat, round, none |
