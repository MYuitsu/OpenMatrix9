# Refit to Tolerance

Làm lại đường cong với ít điểm điều khiển nhất mà vẫn nằm trong dung sai (Rhino FitCrv).

- **Mã lệnh:** `CurveCurveEditToolsRefitToTolerance`
- **Vị trí:** menu Curve, ô số 10
- **Icon:** `Resources/icons/curve-minimal/CurveCurveEditToolsRefitToTolerance.svg`
- **Gọi bằng dòng lệnh:** `CurveCurveEditToolsRefitToTolerance`, `FitCrv`, `Refit`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Chọn đường cần làm khớp lại rồi nhấp phải trong vùng vẽ để xác nhận lựa chọn.
2. Chọn lớp đầu ra và quyết định có giữ đường gốc hay không.
3. Nhập trực tiếp dung sai để áp dụng hoặc dùng `FittingTolerance=0.01` rồi nhấp phải để xác nhận. Nếu không có đường thử nào đạt dung sai tại các điểm đo, lệnh giữ nguyên bản vẽ.

## Tuỳ chọn (lệnh phụ)

- DeleteInput=Yes thay đường gốc. No giữ cả hai.
- OutputLayer=Input dùng lớp của đường gốc. Current dùng lớp hiện hành.
- Degree=3.
- FittingTolerance=0.001.
