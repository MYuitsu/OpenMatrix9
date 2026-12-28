# Interpolate Points

Vẽ đường cong trơn đi qua các điểm bấm.

- **Mã lệnh:** `CurveFreeFormInterpolatePoints`
- **Vị trí:** menu Curve, ô số 3
- **Icon:** `Resources/icons/curve-minimal/CurveFreeFormInterpolatePoints.svg`
- **Gọi bằng dòng lệnh:** `CurveFreeFormInterpolatePoints`, `InterpCrv`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Bấm lần lượt các điểm mà đường cong phải đi qua. Giữ Alt gần điểm đầu để tạm ngừng tự khép.
2. Sau ít nhất ba điểm, nhập `C` rồi Enter để khép trơn hoặc `S` rồi Enter để khép góc.
3. Để giữ đường mở, nhấn Enter hoặc nhấp phải trong vùng vẽ.

## Tuỳ chọn (lệnh phụ)

- Degree: bậc đường cong (1–11).
- Knots: kiểu nút Uniform (đều), Chord (theo khoảng cách), SqrtChord (căn khoảng cách).
- PersistentClose: luôn khép kín khi vẽ.
- StartTangent: bấm điểm đầu rồi hướng tiếp tuyến đầu.
- Close: khép kín trơn; Sharp: khép kín có góc gãy (từ điểm thứ 3).
- EndTangent: bấm điểm cuối rồi hướng tiếp tuyến cuối.
- Undo: bỏ điểm vừa bấm.
