---
name: openmatrix9-chains
description: Dựng dây chuyền, dây cổ, kiềng cổ, choker, dây xích, dây xoắn, chuỗi hạt, chuỗi ngọc, mắt nối hoặc khóa trong OpenMatrix9. Dùng cả cho đoạn dây của lắc và dây treo.
---

# Dây chuyền và chuỗi

Dùng [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md). Tách bản duỗi để kiểm chiều dài và bản uốn theo cổ để kiểm hướng mắt. Không cộng cả hai bản vào số lượng vật tư. Xác định chiều dài mở, chiều dài khi cài, đoạn tăng chỉnh và vị trí mặt dây.

## Mắt xích chuyển động

1. Dựng một mắt bằng `BuilderJump` cho khoen, `SolidTorus` cho mắt tròn đều hoặc `SolidPipe` theo tim oval. Với dây dẹt, dùng `SurfaceSweepSweep1Rail`. Đo kích thước **trong** và cỡ dây sau tạo. Thông số Diameter có thể không phải đường kính lọt lòng.
2. Đặt mắt kế bằng `TransformRotate3D` và `TopIconMove` hoặc `TransformOrient3Points`. Với kiểu xích thường, thử hai mặt phẳng vuông góc. Với mắt dẹt hoặc mắt vặn, lấy góc thật từ mẫu. Kiểm hai mắt luồn qua nhau, không xuyên kim loại. Thử mắt thứ ba và đường lắp trước khi lặp.
3. Đo chiều dài một cụm có hai đầu hoàn chỉnh. Bổ sung đúng **một chu kỳ** rồi đo chênh lệch chiều dài để lấy bước lặp. Với mắt A–B xen kẽ, lặp cả cụm A–B. Dùng `TransformArrayArrayLinear` khi duỗi, `TransformArrayAlongCurve` khi chuyển lên đường dẫn. Ở đoạn cong gắt, kiểm từng khớp, hướng mắt và điểm nối hai chu kỳ.
4. Ví dụ phần mẫu đầu cuối đã gồm khóa dài 24 mm, mỗi chu kỳ thêm 8 mm. Dây 424 mm cần thêm 50 chu kỳ. Nếu còn dư, xử lý ở đầu nối, số mắt lẻ hoặc đoạn chỉnh có thể thay đổi. Tránh scale mắt làm đổi cỡ dây và lỗ.
5. Đếm theo số đối tượng thật sau lặp, xác nhận lệnh có tính cả bản gốc. Đo lại tổng ở tư thế đã quy định. Khóa, khoen trung gian và hai đầu mắt phải còn chuyển động khi yêu cầu.

## Các cấu trúc khác

| Kiểu | Chọn lệnh và nguồn | Xác minh |
|---|---|---|
| Dây thừng xoắn | `Builder_Rope` theo đường dẫn có sẵn. So Threads, ThreadSize, Twists, ThreadSpacing và Cap trong trợ giúp. | Chiều xoắn, số vòng, đầu bịt, giao nhau ở đoạn cong. Dây xoắn không tự tạo cấu trúc xích rời. |
| Chuỗi hạt, ngọc | Hạt cùng loại dùng `TransformArrayAlongCurve`. Hạt thay đổi kích thước dùng `BuilderObjectOnCrv` khi cho phép biến đổi. Với danh sách đá thật có thứ tự, dùng `BuilderGemListOnCrv`. | Kiểm đường xuyên qua lỗ hạt, khoảng nút thắt, cỡ từng hạt, chiều dài hữu dụng và khóa. Hạt trang trí chưa có dữ liệu đá không được cộng vào bảng carat. |
| Dây tennis hoặc dây có nhiều dải | Làm mắt chuẩn theo [lắc tennis](../openmatrix9-bracelets/SKILL.md). Với nhiều tầng, dùng đường dẫn và chiều dài riêng từng dải. | Kiểm mắt giữa, đoạn chuyển cỡ, chiều dài hai bên và vị trí dải khi cùng đeo. |
| Kiềng cứng, choker | Giữ đường trong, độ võng trước và hai đầu sau cổ. Dùng `CurveCurveFrom2Views` khi hai hình chiếu tương ứng, rồi Pipe hoặc Sweep tùy tiết diện. | Kiểm hướng bản, khoảng mở, độ võng và khóa theo cả mặt trước lẫn mặt bên. Không suy đường cổ 3D từ một chu vi. |

**Trang PDF.** A 149–150, 180–186, 231–235. B 13–15, 26–30, 130, 164–166, 191–197, 237–238. C 88. R 91, 154–171. Cách suy bước từ hai lần đo và thử lắp mắt là quy trình OM9 đề xuất. Xem [mã sách](../openmatrix9-command-selection/references/selection.md).
