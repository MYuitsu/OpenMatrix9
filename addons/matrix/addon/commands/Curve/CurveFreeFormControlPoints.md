# Control Point Curve

Vẽ đường cong theo điểm điều khiển (Rhino Curve).

- **Mã lệnh:** `CurveFreeFormControlPoints`
- **Vị trí:** menu Curve, ô số 41
- **Icon:** `Resources/icons/curve-minimal/CurveFreeFormControlPoints.svg`
- **Gọi bằng dòng lệnh:** `CurveFreeFormControlPoints`, `Curve`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Bấm lần lượt các điểm điều khiển. Giữ Alt khi bấm gần điểm đầu để giữ đường mở.
2. Nhấn Enter để kết thúc đường mở. Để khép kín, bấm lại điểm đầu hoặc chọn `Close`. Để vẽ tiếp từ một đầu đường có sẵn, dùng `ContinueCurve`.

## Tuỳ chọn (lệnh phụ)

- Degree=3.
- PersistentClose=No.
- Close: khép trơn; Sharp=Yes khép gãy.
