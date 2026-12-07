# Pattern Builder

40 kiểu lặp hoa văn từ hai tam giác dẫn hướng quanh gốc CPlane thành lưới X × Y.

- **Mã lệnh:** `BuilderPatternBuilder`
- **Vị trí:** menu Builder, ô số 12
- **Icon:** `Resources/icons/builder-minimal/BuilderPatternBuilder.svg`
- **Gọi bằng dòng lệnh:** `BuilderPatternBuilder`, `PatternBuilder`, `Pattern`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Đặt vật thể vào hai tam giác dẫn hướng quanh gốc CPlane và chọn vật thể.
2. Chọn mẫu 1–40, lặp X, Y, tỉ lệ và cỡ ô.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Pattern=` | Mẫu hoa văn (1–40) | 1 | 1 … 40 |
| `XRepeat=` | Lặp X | 3 | 1 … 50 |
| `YRepeat=` | Lặp Y | 3 | 1 … 50 |
| `TileSize=` | Nửa cỡ ô | 5 | 0.2 … 100 |
| `XScale=` | Tỉ lệ X | 100 | 20 … 300 |
| `YScale=` | Tỉ lệ Y | 100 | 20 … 300 |
| `Mirror=` | Đối xứng thành ô | Yes |  |
| `ShowTriangles=` | Hiện tam giác mẫu | Yes |  |
| `AutoSplitTriangles=` | Tự tách 2 tam giác | Yes |  |
| `Triangle1Objects=` | Vật tam giác 1 |  |  |
| `Triangle2Objects=` | Vật tam giác 2 |  |  |
