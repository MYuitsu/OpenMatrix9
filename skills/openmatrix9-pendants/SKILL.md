---
name: openmatrix9-pendants
description: Dựng mặt dây chuyền, mặt cổ, mặt chữ, huy chương, mề đay, locket, charm, pendant và khoen treo bail trong OpenMatrix9. Dùng khi cần giữ hướng treo, chữ, lỗ xuyên hoặc khớp mở.
---

# Mặt dây và charm

Dùng [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md). Xác định mặt đọc, phương trọng lực dự kiến và mốc treo. Ghi chiều cao thân riêng với chiều cao gồm khoen. Đo dây, đầu nối và bộ phận lớn nhất thực sự phải đi qua khoen theo cách lắp.

## Dựng thân

| Mẫu | Cách làm gọn | Điểm dễ sai |
|---|---|---|
| Mặt phẳng, logo, chữ lồng | Khép biên ngoài và các lỗ, kiểm giao bằng `CurveCurveFromObjectsIntersection`. Dùng `SolidExtrudePlanarCurveStraight` với bộ biên đồng phẳng. Dùng `SurfacePlanarCurves` khi chỉ cần mặt. | Giữ lỗ chữ A, O, B. Kiểm các dấu tiếng Việt, nét rời và cầu nối giữa các chữ. So chiều đọc sau Mirror và sau áp lên mặt. |
| Mặt chữ cong, viền bi | `TextOnCurve` theo đường chuẩn. `BuilderBeadOnCrv` rải viền từ một đường riêng. | Đặt seam ở khoảng trống, kiểm ký tự đầu cuối, độ chìm hoặc nổi và đỉnh bi gần khoen. |
| Mặt đá, quầng hoa | Đặt đá chủ và kiểm hướng bằng `BuilderGemLoader`. Chọn `BuilderBezel`, `BuilderHead` hoặc `BuilderHalo`. Dựng lưng đỡ và khoen theo khoảng trống thực. | Cắt dọc qua chóp đá và chân khoen. Kiểm lỗ thoát và dao không cắt đứt liên kết. |
| Vòm, mề đay mở | `SurfaceRevolve` khi đối xứng trục, `SurfaceLoft` khi thay đổi tiết diện. Dựng riêng nắp, thân, lẫy và trục. | Kiểm thể tích bên trong, bề dày và đường quét khi nắp mở. Với phù điêu, chỉ dùng quy trình tạo Mesh khi được phép. |

## Lắp khoen

- Khoen liền dùng `BuilderBailCreator` nếu phiên có lệnh và kiểu phù hợp. Kiểm các tùy chọn Opening, Thickness và Profile trên phiên. Khoen rời dùng `BuilderJump`. Khoen ẩn hoặc xuyên ngang có thể dùng đường tâm và `SolidPipe`, hoặc tạo lỗ bằng dao riêng với `SolidDifference`.
- Dựng bao kích thước đầu dây theo đúng hướng luồn. Thử cả đoạn chuyển hướng ở vào và ra. Ví dụ dây Ø1,2 mm có đầu nối rộng 3 mm phải đi qua thì lỗ tròn Ø2 mm chưa đủ cho đầu tròn Ø3 mm. Nếu lắp đầu sau khi luồn, ghi rõ thứ tự đó.
- Kiểm khoen cố định nối thật với thân. Khoen động phải đan qua lỗ và còn khoảng xoay. So mặt treo trước và cạnh với hướng dây. Chỉ nhận xét cân bằng khi có phân bố khối lượng và điều kiện treo. Với charm xỏ trực tiếp, giữ lỗ thông suốt, tính cả phần chặn cần vượt qua.
- Nếu yêu cầu cả dây, chuyển sang [dây và chuỗi](../openmatrix9-chains/SKILL.md) với cùng kích thước đầu nối. Tách số lượng khoen thuộc mặt và thuộc dây.

**Trang PDF.** A 157, 164–165, 197–203, 219–232. B 65, 130, 203–207, 249–252, 268–270. C 58–67, 88–90. R 241–267, 273–277. `BuilderBailCreator` là mục trong danh mục OM9. Cách kiểm luồn dây và nắp là đề xuất dựng. Xem [mã sách](../openmatrix9-command-selection/references/selection.md).
