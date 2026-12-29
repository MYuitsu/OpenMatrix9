---
name: openmatrix9-bracelets
description: Dựng vòng tay, vòng ximen, kiềng tay, vòng hở, bangle, cuff, lắc tay, lắc chân và lắc tennis trong OpenMatrix9. Dùng khi cần kiểm lòng, khe mở, bản lề, nhịp mắt hoặc khóa.
---

# Vòng tay và lắc

Dùng [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md). Lấy kích thước theo cách đeo. Vòng kín cần lọt bàn tay, vòng mở cần thông số mở và tư thế đóng, lắc mềm cần chiều dài hữu dụng gồm khóa. Đừng tự đổi chu vi cổ tay thành lòng vòng kín hoặc gán sẵn độ nới. Ghi rõ số đo người đeo, kích thước thành phẩm và phần ước lượng.

## Vòng cứng

1. Giữ đường **lòng** trong mặt phẳng vòng. Với lòng tròn dùng `CurveCircleCenterRadius`, với oval dùng `CurveEllipseFromCenter` theo hai bán trục. Một số chu vi duy nhất không xác định được hai trục oval.
2. Nếu dây tròn và lòng tròn kín, `SolidTorus` là lựa chọn trực tiếp. Với oval, lấy `CurveOffsetCurve` ra ngoài nửa đường kính dây làm đường tâm rồi dùng `SolidPipe`. Kiểm hướng offset và sai lệch tại hai đầu trục. Cộng một hằng số vào hai bán trục chỉ xấp xỉ đường cách đều.
3. Với bản dẹt thẳng đều, dùng hai biên kín lồng nhau và `SolidExtrudePlanarCurveStraight`. Với bản thuôn, dùng `SurfaceSweepSweep1Rail` theo tiết diện, hoặc `SurfaceSweepSweep2Rails` để giữ hai mép. Đo dày ở đáy, hai hông và mặt trang trí.
4. Với cuff, đặt hai đầu theo **khe thông thủy sau khi thêm đầu bịt**. Tách diện tích hoa văn khỏi đầu, khóa và bản lề. Với vòng có khớp, giữ riêng hai nửa, trục và chốt. Dùng `TransformRotate3D` trên bản thử quanh đúng trục ở nhiều tư thế. Kiểm va chạm cả đoạn giữa và đường lắp chốt.

Ví dụ lòng oval 58 × 48 mm, dây Ø3 mm. Hai bán trục lòng là 29 và 24 mm. Offset ra ngoài 1,5 mm cho tim dây. Khi đổi sang dây Ød, lấy lại đường lòng gốc, đặt cả offset và bán kính Pipe bằng d/2. Với tiết diện khác, neo điểm trong cùng vào đường lòng khi Sweep. Đo lại lọt lòng 58 × 48 mm sau mỗi lần đổi và kiểm các tiết diện giữa hai trục. Nếu chỉ có bề ngang ngoài, phân biệt phần trang trí nhô thêm với bề dày thân.

## Lắc mềm, lắc tennis và lắc chân

- Trừ phần dài hữu dụng của khóa và hai đầu nối khỏi tổng chiều dài theo cùng mốc đo. Đo bước từ tâm khớp đến tâm khớp ở tư thế duỗi. Chỉ lấy chiều dài khóa thực sự đóng góp, tránh cộng hai lần phần lồng.
- Dựng thử hai hoặc ba mắt gồm ổ, đá và chốt. Dùng `TransformArrayArrayLinear` cho bản duỗi, `TransformArrayAlongCurve` cho dáng đeo nếu hướng mắt phù hợp. Mắt xen kẽ theo [dây và chuỗi](../openmatrix9-chains/SKILL.md). Kiểm lại hai đầu khi đổi số mắt.
- Với tennis, một mắt mẫu có thể mang một viên, nhiều viên hoặc không có đá. Đếm đá từ mẫu lặp và mắt đầu cuối. Giữ mắt và chốt chuyển động độc lập. Đo cả chiều dài khi đóng và góc uốn cần để ôm vòng, không lấy chiều dài dải trang trí thay cho chiều dài lắc.

**Trang PDF.** B 65 nhắc đến bracelet. Cách xác định lòng, lắp khóa và thử chuyển động là suy luận OM9. Công cụ ở A 138–144, 152–154, 180–186, 228–236. B 13–15, 26–29, 130, 164–166. R 64–67, 154–164, 273–277. Xem [mã sách](../openmatrix9-command-selection/references/selection.md).
