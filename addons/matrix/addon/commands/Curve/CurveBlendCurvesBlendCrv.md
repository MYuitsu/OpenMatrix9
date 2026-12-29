# Adjustable Curve Blend

Nối chuyển tiếp chỉnh được (Rhino BlendCrv): chọn hai đầu, chỉnh độ liên tục và độ phình rồi Enter.

- **Mã lệnh:** `CurveBlendCurvesBlendCrv`
- **Vị trí:** menu Curve, ô số 12
- **Icon:** `Resources/icons/curve-minimal/CurveBlendCurvesBlendCrv.svg`
- **Gọi bằng dòng lệnh:** `CurveBlendCurvesBlendCrv`, `BlendCrv`, `AdjustableBlend`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Chọn gần hai đầu đường cần nối.
2. Kéo tay nắm, giữ Shift để chỉnh hai phía cùng lúc hoặc Alt để đổi hướng tiếp tuyến. Nhấn Enter hoặc nhấp phải để tạo đường nối.

## Tuỳ chọn (lệnh phụ)

- Continuity1/Continuity2=Position/Tangency/Curvature/G3/G4 (mặc định Curvature).
- Flip1/Flip2: đảo hướng ở đầu đó.
- Bulge1/Bulge2: độ phình, cũng có thể kéo tay nắm.
- Join: nối đường nối với hai đường cong.
- Ctrl+Shift và nhấp để chọn cạnh BRep. Khi nối có cạnh, Join tạo đường mới và giữ nguyên khối.
