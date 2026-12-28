---
name: openmatrix9-accessories
description: Dựng trâm cài áo, ghim ve áo, brooch, khuy măng sét, kẹp cà vạt, trâm tóc, vương miện, phụ kiện hoặc bộ trang sức phối nhiều món trong OpenMatrix9.
---

# Trâm cài và phụ kiện

Dùng [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md). Bắt đầu từ bộ phận tiếp xúc với áo, tóc hoặc vật mang, rồi mới căn mặt trang trí theo hướng người xem. Nếu ảnh chỉ có mặt trước, giữ chỗ cho cơ cấu phía sau và ghi rõ phần chưa xác định.

## Chọn theo cơ cấu gắn

| Món | Cách dựng | Kiểm lắp |
|---|---|---|
| Trâm, ghim cài áo | Khép đường bao, giữ các lỗ. Dùng `SolidExtrudePlanarCurveStraight` cho thân phẳng hoặc `SurfaceLoft` cho vòm. Tách gối đỡ, kim `SolidCylinder` hay `SolidPipe`, ngàm và trục. | Kiểm chiều kim đến ngàm, khoảng cho vải và quỹ đạo khi mở. So mặt cắt qua chân ổ đá và cụm lưng. |
| Khuy măng sét | Tách mặt, thân nối và thanh xoay. Dùng `SurfaceRevolve` cho mặt tròn xoay, `SolidCylinder` cho trục, `TransformRotate3D` thử thanh ngang. Với khuy nối xích, dùng [cụm mắt](../openmatrix9-chains/SKILL.md). | Kiểm bao kích thước qua lỗ áo ở tư thế luồn, bề ngang chặn và khe khi khóa. Kiểm chữ từng chiếc trước khi nhân cặp. |
| Kẹp cà vạt, kẹp tóc | Dùng đường dọc và `SurfaceSweepSweep1Rail` cho bản cong. Tách hai má, bản lề và phần đàn hồi. Kiểm tâm trục và xu hướng áp hai mặt. | Đo khe đóng, góc mở, khoảng trượt và giao nhau với họa tiết. Hình học tĩnh chưa cho biết lực kẹp. |
| Trâm tóc, lược cài | Một răng mẫu theo đường tâm và tiết diện thuôn. Dùng `TransformArrayArrayLinear` cho chân thẳng hoặc `TransformArrayAlongCurve` cho chân cong. | Kiểm khoảng giữa chân và đầu răng, hướng cong, đầu bo, liên kết từng răng với sống lược. |
| Vương miện, tiara | Giữ đường ôm đầu theo mặt bằng và hình chiếu đứng. Dựng mô típ giữa, một bên, rồi `TopIconMirror` nếu đối xứng. Dùng `BuilderObjectOnCrv` cho họa tiết nhỏ dần. | Đo cao đỉnh giữa, bề rộng mở, hướng chân răng hoặc lỗ buộc. Đặt đá đúng cỡ sau biến đổi hoa văn. |

Với chi tiết chuyển động, giữ mỗi bộ phận độc lập. Kiểm hai tư thế giới hạn và nhiều vị trí giữa. Khi cần mô phỏng cơ khí liên tục, báo rõ phạm vi đã kiểm. Không tự hợp kim, trục, nắp hoặc ngàm vào cùng thân.

## Bộ trang sức đồng mẫu

Tách họa tiết gốc khỏi bộ phận gắn. Chốt kích thước đá, tỷ lệ viền và chiều đọc chung rồi mở đúng hướng dẫn cho [nhẫn](../openmatrix9-rings/SKILL.md), [bông tai](../openmatrix9-earrings/SKILL.md), [mặt dây](../openmatrix9-pendants/SKILL.md), [vòng](../openmatrix9-bracelets/SKILL.md) hay [dây](../openmatrix9-chains/SKILL.md). Mỗi món có mốc và số lượng riêng.

Ví dụ một mặt dây có một đá chủ và 16 đá tấm, mỗi bông có một chủ và 10 tấm. Cả bộ ba chiếc có 3 chủ và 36 tấm. Khi cỡ chủ khác nhau, tách từng cỡ ở bảng tổng. Loại bản gốc dự phòng và bản thử khỏi số lượng. Nếu đổi tỷ lệ, dựng lại chấu và dao theo viên thật.

**Trang PDF.** A 82–86, 164–165, 180–195, 227–243. B 13–15, 26–30, 164–166, 200–207. R 143–171, 241–262, 269–280. Các sách cung cấp thao tác hình học. Bảng cơ cấu và quy trình ghép bộ là cách vận dụng đề xuất cho OM9. Xem [mã sách](../openmatrix9-command-selection/references/selection.md).
