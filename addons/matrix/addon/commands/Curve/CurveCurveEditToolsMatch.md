# Match Curve

Khớp đầu một đường cong vào đầu đường cong khác (Rhino Match).

- **Mã lệnh:** `CurveCurveEditToolsMatch`
- **Vị trí:** menu Curve, ô số 52
- **Icon:** `Resources/icons/curve-minimal/CurveCurveEditToolsMatch.svg`
- **Gọi bằng dòng lệnh:** `CurveCurveEditToolsMatch`, `Match`, `MatchCrv`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Select open curve to change - select near end.
2. Select open curve to match - select near end.
3. Chỉnh tuỳ chọn, Enter.

## Tuỳ chọn (lệnh phụ)

- Continuity=Position/Tangency/Curvature (mặc định Curvature).
- PreserveOtherEnd=None/Position/Tangency/Curvature.
- AverageCurves: cả hai đường cùng đổi, gặp nhau ở giữa.
- Join: nối hai đường sau khi khớp.
- Merge: gộp thành một đường (khi Continuity=Curvature).
