# Revolve

Xoay profile quanh trục (mặt tròn xoay chính xác).

- **Mã lệnh:** `SurfaceRevolve`
- **Vị trí:** menu Surface, ô số 16
- **Icon:** `Resources/icons/surface-minimal/SurfaceRevolve.svg`
- **Gọi bằng dòng lệnh:** `SurfaceRevolve`, `Revolve`
- **Cách chạy:** nhấn Enter hoặc nhấp phải trong vùng vẽ để gửi giá trị hay xác nhận bước hiện tại. Esc để huỷ. [Chuột và phím tắt](../../surface-input.md)

## Cách dùng

1. Chọn đường biên dạng và xác nhận.
2. Chọn đầu trục, nhấn Enter để dùng hướng Z của CPlane hoặc chọn điểm cuối.
3. Đặt StartAngle nếu cần, chọn hoặc nhập góc xoay rồi xác nhận.

## Tuỳ chọn (lệnh phụ)

- Angle, Start trong bảng BUILDERS.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SplitAtTangents=` | Tách mặt tại chỗ gãy (Revolve) | No |  |
| `Angle=` | Góc xoay | 360 | 1 … 360 |
| `Start=` | Góc bắt đầu | 0 | -360 … 360 |
