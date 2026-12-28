---
name: openmatrix9-command-selection
description: Chọn lệnh dựng hoặc sửa trang sức trong OpenMatrix9, nhất là nhẫn từ ảnh qua MCP Live. Dùng trước khi vẽ để chọn Curve, NURBS, BRep, Builder, SubD theo đầu ra, đường dựng, History và yêu cầu không dùng Mesh. Không dùng để triển khai lệnh trong mã nguồn.
---

# Chọn lệnh dựng trang sức trong OM9

Đọc hướng dẫn dự án và openmatrix9-workflow. Với ảnh nhẫn, dùng openmatrix9-ring-from-image để chốt số đo, cỡ đá, trục và chi tiết ước lượng. Với phiên trực tiếp, theo om9-live về cửa sổ, quyền và giao thức. Coi công thức mẫu là một lựa chọn có điều kiện. Khi mẫu dùng Mesh hoặc xóa đường dựng trái yêu cầu hiện tại, thay tuyến dựng ngay từ đầu.

## Chọn theo món

Với một món cụ thể, mở đúng dòng và [quy trình dùng chung](references/jewelry.md). Khi đã ở skill của món, tiếp tục phần quyết định bên dưới, tránh mở lại các tệp đã đọc. Nếu chỉ hỏi một lệnh, tra thẳng [bảng chọn lệnh](references/selection.md).

| Món | Điểm cần quyết định |
|---|---|
| [Nhẫn trơn, nhẫn cặp, solitaire, halo, eternity, signet](../openmatrix9-rings/SKILL.md) | Ni, thân, vai, ổ và đổi cỡ |
| [Bông tai, bông tay, hoa tai, khuyên nụ, khoen, bông thả](../openmatrix9-earrings/SKILL.md) | Chốt, khóa, hai bên và số đá mỗi chiếc |
| [Vòng tay, ximen, cuff, lắc tay, lắc chân, tennis](../openmatrix9-bracelets/SKILL.md) | Lòng, khe mở, bản lề và chiều dài |
| [Mặt dây, mề đay, mặt chữ, charm](../openmatrix9-pendants/SKILL.md) | Lỗ chữ, hướng treo và khoen luồn dây |
| [Dây chuyền, chuỗi hạt, kiềng cổ, dây xoắn, mắt xích](../openmatrix9-chains/SKILL.md) | Bước mắt, nhịp lặp, khóa và chiều dài hữu dụng |
| [Trâm cài áo, khuy măng sét, trâm tóc, vương miện, bộ trang sức](../openmatrix9-accessories/SKILL.md) | Cơ cấu gắn, chuyển động và thống kê cả bộ |

Chia đá tròn cùng cỡ trên cung hoặc vòng bằng [công cụ tính số viên và vị trí](references/jewelry.md#tính-sơ-bộ-cho-một-hàng-đá-tròn). Khi cần đối chiếu thao tác, tra [chỉ mục bốn manual](references/manual-map.md).

## Quyết định trước khi vẽ

1. Xác định thứ người dùng sẽ sửa sau này, ví dụ cỡ lòng, bề rộng vai, số đá hay độ cong chấu. Phân biệt **chỉ Curve**, **Curve và mặt/khối**, **cần tự cập nhật**, **cho phép Mesh** và **cần bản đúc**. Không mặc định một yêu cầu bao hàm các yêu cầu còn lại.
2. Tra [bảng chọn lệnh](references/selection.md) theo chi tiết. Ghi ngắn cho từng nhóm đầu vào cần giữ, lệnh, loại đầu ra và phép kiểm. Loại phương án không đạt độ chính xác hoặc không cho phép sửa đúng thông số trước khi so tốc độ. Khi nhiều lệnh cùng đáp ứng yêu cầu hình học và khả năng chỉnh sửa, **ưu tiên lệnh chuyên dụng, ít thao tác, hỗ trợ xử lý hàng loạt và giữ được History khi cần**.
3. Tìm ID và tùy chọn bằng `om9_menu`. Kiểm [bằng chứng OM9](references/runtime.md) theo bản đang chạy. Sách mô tả Matrix/Rhino, menu chỉ cho biết có lệnh. Khi người dùng cấm Mesh, tránh cả thao tác trung gian tạo đối tượng Mesh. Không thử nhánh chưa rõ đầu ra trên tài liệu đích nếu đã có cách an toàn.
4. Chạy một chi tiết đại diện trước khi nhân hàng. So `om9_state` trước/sau theo ID, loại hình học, lớp, tọa độ và dữ liệu gắn kèm. Nếu sai, dừng nhóm đó, xác định trạng thái thật rồi chọn lại. Không tự xóa, thay tài liệu hoặc hạ điều kiện để hoàn thành nhanh.

## Giữ khả năng sửa

- **Sửa trực tiếp** cần kiểm thao tác phù hợp như điểm điều khiển Curve/Surface, mặt khối hoặc tham số Builder còn mở được.
- **Dựng lại** cần giữ đủ đường gốc, thứ tự chọn, hướng, seam, trục, bán kính và tùy chọn. Khi không có History, nói rõ cần chạy lại lệnh nào sau khi sửa đường.
- **Tự cập nhật** chỉ xác nhận sau khi thử chỉnh nguồn trên bản thử được phép, đo thay đổi đúng ở đầu ra, hoàn tác và kiểm lại sau mở tệp. Có metadata, Undo, nút Edit hay cùng màu chưa chứng minh liên kết.
- Với thân nhẫn lòng tròn bốn tiết diện, kiểm tra cả cực trị giữa các tay nắm và độ thẳng theo bán kính của Sweep 2 History sau khi lưu, mở lại.
- Dùng Mesh Mapper để ánh xạ bản sao mesh giữa hai đường dẫn. Chuyển NURBS sang mesh dùng MeshFromNURBSObject. Join History phải giữ đường cha và liên kết cập nhật của đường con.

Khi cần tiếp tục thiết kế, ưu tiên giữ đường gốc trên lớp riêng. Tách vật liệu, đá và dao. Chuyển về lớp đích trước khi tạo mặt/khối. Xác minh lớp thực tế vì Builder có thể tự gán. Ẩn lớp dựng khi cần xem sạch nếu giao diện hỗ trợ. Đừng dùng Delete để thay thao tác ẩn.

Trước khi cắt, hợp khối hay chuyển đổi khó đảo ngược, giữ một phiên bản chỉnh được. Xác minh loại hình học, số lượng, kích thước, tiếp xúc và cạnh hở theo phạm vi yêu cầu. Dùng [hướng dẫn kiểm trạng thái](references/runtime.md) nếu có JSON. Bàn giao kèm lớp nào để sửa, thao tác dựng lại và giới hạn đã thấy.
