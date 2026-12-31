# Quick Curve Blend

Nối nhanh hai đầu đường cong bằng đường chuyển tiếp (Rhino Blend): bấm gần đầu cần nối của mỗi đường.

- **Mã lệnh:** `CurveBlendCurvesBlendCurves`
- **Vị trí:** menu Curve, ô số 11
- **Icon:** `Resources/icons/curve-minimal/CurveBlendCurvesBlendCurves.svg`
- **Gọi bằng dòng lệnh:** `CurveBlendCurvesBlendCurves`, `Blend`, `QuickBlend`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Nhấp gần đầu cần nối trên từng đường. Lệnh tạo một đường riêng sau lần chọn thứ hai.
2. Muốn đặt hướng, bật AtAngle trước khi chọn đủ hai đường. Nhấp điểm trên đường đầu rồi nhấp điểm chỉ hướng. Giữ Shift để khóa theo tiếp tuyến hoặc phương vuông góc.

## Tuỳ chọn (lệnh phụ)

- Continuity1 và Continuity2 đặt độ liên tục cho từng đầu. Có thể chọn Position, Tangency hoặc Curvature.
- Bật Perpendicular trước lần chọn cạnh để đi theo pháp tuyến của mặt đơn tại điểm nhấp. Cạnh chung của nhiều mặt cần xác định mặt trước.
- Ctrl+Shift và nhấp để chọn cạnh BRep theo hướng của cạnh.
- Bật Record History để đường nối riêng cập nhật khi di chuyển đường nguồn có hình học chính xác. Liên kết này cần hai đường độc lập.
