# Kiểm lệnh theo phiên OM9

## Thao tác và bằng chứng

Đọc `om9_state` đầu tiên. Xác nhận ID tài liệu, cửa sổ, đơn vị và lệnh đang chạy. Tăng limit nếu danh sách bị cắt. Đối với tài liệu mới chỉ bắt đầu ở bản trống riêng. Tìm theo menu và ID bằng `om9_menu`, gọi `om9_dispatch` với `origin=menu`. Chọn ID đúng thứ tự, dùng `om9_point` cho tọa độ và từng `om9_command` cho tùy chọn. Đọc cả prompt, result.ok, thay đổi và trạng thái sau khi tác vụ nền kết thúc. Một Builder có thể còn prompt dù phase là Idle.

**Quan sát trong một cấu hình OM9 Matrix ngày 14-12-2026.** Kiểm lại theo bản đang chạy. Các quan sát này không chứng minh mọi chế độ của một lệnh.

| Đường đi | Đã thấy | Cách quyết định |
|---|---|---|
| BuilderRingRail, CurveFreeFormInterpolatePoints, CurveCircleCenterRadius | Curve, gồm Circle và NURBS | Kiểm tâm, trục và bán kính. Từ chối thay rail cũ khi cần giữ nhiều rail. |
| SurfaceLoft, 32 tiết diện NURBS kín theo thứ tự, Closed=Yes, Seams=Natural | Một Surface bậc 3 × 3 và giữ tiết diện | Kiểm hai mép thực sự gặp nhau và dung sai. Tùy chọn Closed chưa chứng minh khối kín. Chỉnh tiết diện rồi Loft lại khi chưa xác nhận History. |
| SolidPipe trên đường nội suy | Brep và Curve nguồn vẫn còn | Với ống hở đường tâm, đặt Cap theo thiết kế, nhập cả bán kính đầu lẫn cuối nếu hỏi, Enter khi hỏi điểm đổi bán kính. Kiểm tự cắt ở góc gấp. |
| SolidGVDMultiPipe trên nhiều trục thẳng | Đã tạo Brep nhưng có lượt Save As báo `missing BRep save topology proof` | Thử lưu và đọc lại nhóm nhỏ trước khi nhân. Nếu gặp lỗi, giữ trục và mốc đã lưu, kiểm trạng thái, dùng SolidPipe đơn trên từng trục. Đã lưu được chấu thử đơn. |
| BuilderGemLoader với BRep=Yes, TransformRotate3D | Brep có om9.gem, đổi hướng được | Kiểm thông số, tọa độ, hướng trục sau xoay và sau mở lại. Dùng bản có OCCT. Nếu thiếu BRep thì giữ đường tham chiếu và báo phần thiếu. |
| ClayooCreationRing, ClayooCreationPipe, ClayooPrimitivesSphere | Mesh sau xác nhận | Tránh khi cấm Mesh, dù tên lệnh có Ring hoặc Pipe. |
| BuilderGemOnCrv ở chế độ đã chạy, BuilderProngAdder Flow, BuilderGemLoader BRep=No | Mesh, một số có thông số | Khi cấm Mesh, dùng vị trí theo rail + Gem Loader BRep + Rotate 3D, chấu bằng Solid Pipe. Không suy ra các biến thể cũng có BRep. |
| BuilderGemCutterLibrary trên thân Mesh | Thay lưới của thân | Chưa xác nhận đường cắt NURBS/BRep. Không dùng kết quả này làm bằng chứng khoét được Surface. |

Trong bộ lớp mặc định, `Layer=16` chọn Creation và `Layer=4` chọn Metal 04. Đọc lại tên sau khi đổi. Khi thêm đá hãy để OM9 tự nhóm. Không suy ra kiểu đối tượng từ màu hoặc lưới tam giác dùng cho viewport. Khi menu không có chức năng ẩn lớp, có thể giữ Creation hiện và chỉ rõ cách tắt bằng Layers.

## Kiểm JSON chỉ đọc

Chạy từ thư mục skill với trạng thái đầy đủ, gồm cả đối tượng đang ẩn. Ví dụ khi người dùng yêu cầu bản Curve không Mesh có đường dựng riêng và có đá:

```text
rtk proxy python scripts/check_geometry.py final.json --no-mesh --curve-layer Creation --keep-curve-ids guides.json --gem-brep
```

`guides.json` là om9_state trước khi tạo đầu ra hoặc danh sách JSON các ID Curve phải giữ. Có thể bỏ tùy chọn này nếu chưa lưu mốc. Dùng `--curves-only` cho yêu cầu chỉ vẽ đường. Kiểm trên tài liệu mới độc lập. Các cờ xét toàn bộ bản, không dùng để kết luận về phần mới trong tài liệu hỗn hợp. Đếm cỡ và màu đá với count_gems.py của openmatrix9-ring-from-image.

Công cụ chỉ kiểm kê kiểu, lớp, ID và đá được đánh dấu. Từ chối instance không rõ nội dung trong chế độ không Mesh. Không đo hình học, không suy ra History, độ kín, độ bền hoặc khả năng đúc. Khi kiểm sau lưu, đọc lại đúng tệp vừa tạo, so ID, placement, lớp và metadata. Phân biệt cảnh báo thiếu module phát lại với mất đối tượng.
