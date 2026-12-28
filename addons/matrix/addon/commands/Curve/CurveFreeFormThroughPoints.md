# Curve Through Points

Dựng đường cong lấy các điểm đã chọn làm điểm điều khiển (Rhino CurveThroughPt).

- **Mã lệnh:** `CurveFreeFormThroughPoints`
- **Vị trí:** menu Curve, ô số 26
- **Icon:** `Resources/icons/curve-minimal/CurveFreeFormThroughPoints.svg`
- **Gọi bằng dòng lệnh:** `CurveFreeFormThroughPoints`, `CurveThroughPt`, `CrvThroughPt`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Select points for control points of curve, Enter.

## Tuỳ chọn (lệnh phụ)

- Degree=3.
- CurveType=ControlPoint: điểm là điểm điều khiển; Interpolated: đường đi qua các điểm.
- Knots=Uniform/Chord/SqrtChrd: cách chia nút khi Interpolated.
