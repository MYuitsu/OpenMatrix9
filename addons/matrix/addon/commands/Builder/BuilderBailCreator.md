# Bail Creator

Khoen móc mặt dây (bail) theo kiểu và tiết diện dây, đặt trên đỉnh mặt dây đang chọn.

- **Mã lệnh:** `BuilderBailCreator`
- **Vị trí:** menu Builder, sau các icon có sẵn (icon đi kèm add-on, chỉ hiện khi add-on bật)
- **Icon:** `icons/BuilderBailCreator.svg` (trong gói add-on)
- **Gọi bằng dòng lệnh:** `BuilderBailCreator`, `BailCreator`, `Bail`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn mặt dây (không bắt buộc).
2. Chỉnh kiểu, tiết diện, cao, rộng, sâu, dày.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Style=` | Bail Style | pear | pear, rabbit, hidden, v, oval |
| `Profile=` | Wire Profile | half_round | half_round, flat, comfort, knife, round |
| `Height=` | Height | 8 | 4 … 40 |
| `Width=` | Bottom Width | 3.2 | 0.6 … 20 |
| `TopWidth=` | Top Width | 4.2 | 0.6 … 24 |
| `Opening=` | Opening Depth | 3 | 2 … 25 |
| `Thickness=` | Wire Thickness | 1.1 | 0.3 … 5 |
| `Pinch=` | Pinch | 55 | 20 … 120 |
