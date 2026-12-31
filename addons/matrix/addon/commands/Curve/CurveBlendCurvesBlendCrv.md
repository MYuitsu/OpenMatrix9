# Adjustable Curve Blend

Nối chuyển tiếp chỉnh được (Rhino BlendCrv): chọn hai đầu, chỉnh độ liên tục và độ phình rồi Enter.

- **Mã lệnh:** `CurveBlendCurvesBlendCrv`
- **Vị trí:** menu Curve, ô số 12
- **Icon:** `Resources/icons/curve-minimal/CurveBlendCurvesBlendCrv.svg`
- **Gọi bằng dòng lệnh:** `CurveBlendCurvesBlendCrv`, `BlendCrv`, `AdjustableBlend`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Nhấp gần đầu cần nối trên mỗi đường. Chọn Edges để nhấp cạnh, Point để đặt điểm hoặc Curves để trở lại chọn đường.
2. Kéo tay nắm màu vàng để chỉnh độ phình. Giữ Shift để chỉnh cả hai đầu hoặc Alt để đổi hướng. Nhấp phải hoặc nhấn Enter để tạo đường nối.

## Tuỳ chọn (lệnh phụ)

- Continuity1 và Continuity2 nhận Position, Tangency, Curvature, G3 hoặc G4. Đầu chỉ có vị trí không có tay nắm tiếp tuyến.
- Flip1 và Flip2 đổi sang đầu kia của đường hở. Reset đặt lại độ phình và hướng đã kéo.
- Bulge1 và Bulge2 đặt độ phình bằng số. ShowCurvature bật đồ thị độ cong khi xem trước.
- Trim cắt đường hở tại vị trí đã nhấp. Chọn trước cả đường sẽ dùng đầu mút.
- Join ghép đường nối và đường nguồn. Khi chọn cạnh BRep, Join tạo đường mới và giữ nguyên khối.
- Bật Record History để đường nối riêng cập nhật khi di chuyển đường nguồn có hình học chính xác. Liên kết này cần hai đường độc lập.
