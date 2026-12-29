# Polyline

Vẽ đường gấp khúc gồm đoạn thẳng và cung tròn nối tiếp nhau.

- **Mã lệnh:** `CurvePolylinePolyline`
- **Vị trí:** menu Curve, ô số 1
- **Icon:** `Resources/icons/curve-minimal/CurvePolylinePolyline.svg`
- **Gọi bằng dòng lệnh:** `CurvePolylinePolyline`, `Polyline`
- **Cách chạy:** làm theo lời nhắc. Khi chờ xác nhận, nhấn Enter hoặc nhấp chuột phải trong vùng vẽ để gửi cả giá trị đang gõ. Nhấn Esc để huỷ. [Chuột và phím tắt](../../curve-input.md)

## Cách dùng

1. Bấm điểm đầu.
2. Bấm các điểm tiếp theo hoặc nhập `x,y` hay `@dx,dy`. Gõ một số để đặt chiều dài đoạn.
3. Chọn `Mode=Arc` để vẽ cung tiếp tuyến với đoạn trước. Dùng `Direction` để chọn hướng đầu cung hoặc `Center` để chọn tâm.
4. Bấm lại điểm đầu để khép kín. Giữ Alt khi bấm gần điểm đầu để giữ đường mở. Nhấn Enter hoặc nhấp phải trong vùng vẽ để kết thúc.

## Tuỳ chọn (lệnh phụ)

- PersistentClose: luôn khép kín khi vẽ.
- Close: khép kín và kết thúc (từ điểm thứ 3).
- Mode=Line/Arc: vẽ đoạn thẳng hay cung tròn.
- Helpers: hiện đường gợi ý tiếp tuyến và trục X/Y.
- Length: khoá chiều dài đoạn tiếp theo.
- Undo: bỏ điểm vừa bấm.
