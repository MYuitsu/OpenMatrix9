# Gallery

Giác lòng: vẽ đường kín, chiếu lên nhẫn (theo ni) và đục lỗ theo thư viện, lỗ luôn nằm gọn trong đường.

- **Mã lệnh:** `BuilderGallery`
- **Vị trí:** menu Builder, sau các icon có sẵn (icon đi kèm add-on, chỉ hiện khi add-on bật)
- **Icon:** `icons/BuilderGallery.svg` (trong gói add-on)
- **Gọi bằng dòng lệnh:** `BuilderGallery`, `Gallery`, `GalleryBuilder`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Vẽ đường kín ở khung Top/Right, chọn đường (và Ring Rail nếu có).
2. Gọi lệnh (hoặc gọi lệnh rồi chọn), Enter: hiện panel và xem trước trên nhẫn.
3. Chỉnh mẫu lỗ, kích thước, độ dài, khoảng cách, độ dày.
4. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SizeSystem=` | Region | us | us, iso, diameter |
| `RingSize=` | Ring Size | 7 | 0 … 80 |
| `Pattern=` | Hole Pattern | circle | none, circle, oval, square, diamond, hexagon, heart, teardrop, triangle |
| `Direction=` | Direction | outward | outward, inward |
| `Thickness=` | Thickness | 0.8 | 0.2 … 5 |
| `HoleSize=` | Hole Size | 1.2 | 0.2 … 10 |
| `HoleLength=` | Hole Length | 100 | 30 … 400 |
| `Spacing=` | Spacing | 0.5 | 0.1 … 10 |
| `Border=` | Border | 0.6 | 0.1 … 10 |
| `Rotation=` | Hole Rotation | 0 | -180 … 180 |
| `Stagger=` | Stagger Rows | Yes |  |
