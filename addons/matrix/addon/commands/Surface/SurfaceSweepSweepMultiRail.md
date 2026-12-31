# Sweep Multi Rail

Quét qua ba ray trở lên: tiết diện đi qua mọi ray.

- **Mã lệnh:** `SurfaceSweepSweepMultiRail`
- **Vị trí:** menu Surface, ô số 19
- **Icon:** `Resources/icons/surface-minimal/SurfaceSweepSweepMultiRail.svg`
- **Gọi bằng dòng lệnh:** `SurfaceSweepSweepMultiRail`, `SweepMultiRail`
- **Cách chạy:** nhấn Enter hoặc nhấp phải trong vùng vẽ để gửi giá trị hay xác nhận bước hiện tại. Esc để huỷ. [Chuột và phím tắt](../../surface-input.md)

## Cách dùng

1. Khởi động lệnh rồi chọn từ hai đến bốn ray theo thứ tự và nhấn Enter.
2. Chọn ít nhất hai tiết diện, nhấn Enter để quét. Nếu đã chọn sẵn từ ba đường trước khi mở lệnh, Lamynus dùng các đường đó làm ray.

## Tuỳ chọn (lệnh phụ)

- Closed: tiết diện kín.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SweepTolerance=` | Dung sai quét (mm) | 0.001 | 0 … 1 |
| `Closed=` | Tiết diện kín | Yes |  |
