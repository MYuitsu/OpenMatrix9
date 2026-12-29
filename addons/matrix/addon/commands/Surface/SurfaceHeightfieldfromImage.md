# Heightfield from Image

Mặt nổi theo độ sáng ảnh (PNG, BMP, PGM).

- **Mã lệnh:** `SurfaceHeightfieldfromImage`
- **Vị trí:** menu Surface, ô số 30
- **Icon:** `Resources/icons/surface-minimal/SurfaceHeightfieldfromImage.svg`
- **Gọi bằng dòng lệnh:** `SurfaceHeightfieldfromImage`, `Heightfield`
- **Cách chạy:** nhấn Enter hoặc nhấp phải trong vùng vẽ để gửi giá trị hay xác nhận bước hiện tại. Esc để huỷ. [Chuột và phím tắt](../../surface-input.md)

## Cách dùng

1. Chọn tệp ảnh trong BUILDERS.
2. Chọn góc đầu rồi chọn góc đối diện, giữ Shift để giữ tỉ lệ ảnh. Có thể nhập chiều dài.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `File=` | Tệp ảnh (PNG, BMP, PGM) |  |  |
| `Width=` | Rộng | 20 | 0.5 … 500 |
| `Height=` | Cao tối đa | 1 | 0.01 … 100 |
| `Density=` | Mật độ | 60 | 4 … 300 |
| `Invert=` | Đảo sáng / tối | No |  |
