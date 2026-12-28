---
name: openmatrix9-earrings
description: Dựng hoặc sửa bông tai, bông tay, hoa tai, khuyên tai, ear cuff, stud, hoop, huggie, ear jacket và bông thả trong OpenMatrix9. Dùng khi cần một chiếc, một đôi hoặc cặp trái phải khác nhau.
---

# Bông tai và hoa tai

Dùng [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md). B phân biệt các loại trang sức ở trang 65. Cấu tạo chốt, khóa, hành trình và cách ghép đôi dưới đây là gợi ý OM9 cần đối chiếu mẫu thực.

## Dựng một chiếc chuẩn

Chốt số chiếc, mặt trước, hướng lên khi đeo và phía tiếp xúc tai. Dùng tâm chốt hoặc tâm lỗ treo làm mốc. Tách kích thước mặt trang trí, chiều sâu ổ, phần chốt nhô khỏi lưng và bề dày nút. Khi chỉ có ảnh trước, ghi rõ kiểu lưng và khóa đang giả định.

| Kiểu | Lệnh nên xét | Kiểm trước khi nhân đôi |
|---|---|---|
| Nụ một viên, nụ halo | `BuilderGemLoader` đặt đá, `BuilderHead` hoặc `BuilderBezel` tạo ổ, `BuilderHalo` nếu có quầng. Chốt thẳng dùng `SolidCylinder`, chốt cong dùng đường tâm và `SolidPipe`. | Cắt dọc trục chốt. Chân chốt phải nối với lưng ổ, tránh chóp đá và đường dao. Giữ nút tháo rời tách khỏi chốt. Kiểm không có rail nhẫn phát sinh làm nhầm kích thước. |
| Bông khoen, huggie | Khoen tròn kín tiết diện tròn dùng `SolidTorus` nếu đúng hình. Khoen mở dùng `CurveArcCenterStartAngle` và `SolidPipe`. Bản dẹt hoặc thuôn dùng `SurfaceSweepSweep1Rail`. | Đo lòng, góc mở, hai đầu và hướng chốt. Chừa vùng bản lề, lẫy trước khi chia đá. Với đá trong và ngoài, đặt riêng từng hàng theo mặt nhìn thấy. |
| Móc và bông thả | Giữ đường móc bằng `CurveFreeFormInterpolatePoints`. Dùng `SolidPipe` cho dây tròn, `BuilderJump` cho khoen. Phần thả theo [mặt dây](../openmatrix9-pendants/SKILL.md). | Đo chiều dài từ mốc treo đến điểm thấp nhất. Thử tư thế thẳng và nghiêng. Kiểm lỗ xỏ, khoen đan thật và khoảng quét giữa các tầng. |
| Ear cuff, ear jacket | Dựng theo cung hở và tiết diện. Với jacket, lấy trục chốt xuyên làm chuẩn cho lỗ ở chi tiết sau tai. | Kiểm khe mở theo mẫu, độ lệch hai mặt và phần có thể tháo. Không suy độ đàn hồi chỉ từ hình học. |

## Ghép đôi

- Mẫu giống hệt dùng `TopIconDuplicate`. Mẫu ôm trái và phải dùng `TopIconMirror` với Copy=Yes trên mặt phẳng đã xác định. Với chữ, logo, ren hay khóa có chiều, đặt lại riêng phần cần giữ hướng. Đôi bất đối xứng cần hai danh sách chi tiết.
- Chọn toàn bộ cụm cần sao chép bằng ID, gồm cả đá và khóa nếu thuộc phạm vi. Sau khi sao chép, so vị trí thế giới, hướng chốt, dữ liệu đá và số lượng của từng bên. Không suy từ tên hoặc tọa độ cục bộ của bản sao.
- Ví dụ mỗi chiếc có một đá chủ và 12 viên tấm thì cả đôi có 2 chủ và 24 tấm. Nếu phiếu ghi 24 tấm cho cả đôi, đối chiếu số trên từng chiếc trước khi chia. Tách tổng trọng lượng mỗi bên khi có vật liệu và thể tích hợp lệ.

**Trang PDF.** A 82–84, 142–144, 180–183, 231–236. B 13–15, 65, 130, 203–208, 243–263. R 88–91, 149–171. Xem [mã sách](../openmatrix9-command-selection/references/selection.md).
