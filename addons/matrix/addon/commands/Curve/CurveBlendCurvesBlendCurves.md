# Quick Curve Blend

Nối nhanh hai đầu đường cong bằng đường chuyển tiếp (Rhino Blend): bấm gần đầu cần nối của mỗi đường.

- **Mã lệnh:** `CurveBlendCurvesBlendCurves`
- **Vị trí:** menu Curve, ô số 11
- **Icon:** `Resources/icons/curve-minimal/CurveBlendCurvesBlendCurves.svg`
- **Gọi bằng dòng lệnh:** `CurveBlendCurvesBlendCurves`, `Blend`, `QuickBlend`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Nếu cần đặt hướng, bật `AtAngle` trước khi chọn đủ hai đường.
2. Bấm gần hai đầu đường cần nối. Với `AtAngle`, bấm điểm trên đường đầu và một điểm chỉ hướng. Giữ Shift để chọn hướng tiếp tuyến hoặc vuông góc.

## Tuỳ chọn (lệnh phụ)

- Continuity1, Continuity2=Position/Tangency/Curvature cho từng đầu (mặc định Curvature), như Blend của Rhino 5.
- AtAngle đặt hướng tại điểm trên đường đầu. Dùng Ctrl+Shift và nhấp cạnh BRep để chọn cạnh.
