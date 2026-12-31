# Rebuild Curve

Dựng lại đường cong với số điểm điều khiển và bậc mới (Rhino Rebuild): nút đều, giữ hai đầu, báo độ lệch lớn nhất.

- **Mã lệnh:** `OthersCurveRebuild`
- **Vị trí:** menu Curve, ô số 9
- **Icon:** `Resources/icons/curve-minimal/OthersCurveRebuild.svg`
- **Gọi bằng dòng lệnh:** `OthersCurveRebuild`, `Rebuild`, `RebuildCrv`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Chọn các đường cần dựng lại rồi nhấp phải trong vùng vẽ.
2. Bấm vào ô Degree hoặc PointCount, nhập số nguyên rồi nhấn Enter để áp dụng giá trị trong ô.
3. Bật Preview để xem đường mới và dấu chỉ nơi có độ lệch lớn nhất trong các điểm đã lấy mẫu trên đường gốc. Tắt Preview để ẩn cả hai.
4. Bấm OK hoặc nhấp phải trong vùng vẽ để hoàn tất. Bấm Cancel để giữ nguyên bản vẽ.

## Tuỳ chọn (lệnh phụ)

- PointCount mặc định là 10. Chọn ít nhất Degree + 1 điểm, tối đa 400 cho đường kín hoặc 401 cho đường mở trong bộ khớp hiện tại.
- Degree mặc định là 3, cho phép từ 1 đến 11.
- DeleteInput=Yes thay đường gốc. No giữ đường gốc và thêm đường mới.
- CurrentLayer=Yes đặt kết quả trên lớp hiện hành. No dùng lớp của từng đường nguồn.
- SelectMasterCurve lấy số điểm và bậc của đường mẫu.
