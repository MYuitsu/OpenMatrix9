# Box và Sphere khi thiếu bộ nhớ

## Phục hồi qua từng khung giao diện

- Phục hồi bộ nhớ theo từng lượt: trong các fixture đã kiểm, ứng dụng thử lại tối đa một lần và xóa tối đa một Undo cũ mỗi khung giao diện; người dùng có thể dừng, nhưng các bước đã xóa trước đó không thể khôi phục. Nếu lựa chọn đổi giữa các lượt thì dừng trước lần xóa tiếp theo; bản vẽ và Redo được giữ khi chưa commit. Desktop và thời gian của một phép kernel riêng chưa chứng minh. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Với Sphere và Box Cube chọn điểm viewport trong fixture đã kiểm, nếu dòng lệnh đổi khi đang chờ phục hồi thiếu bộ nhớ thì dừng trước khi xóa Undo, giữ bản vẽ, Undo/Redo và dữ liệu chờ. Không suy rộng sang mọi chế độ, RAM thật hay desktop. Bằng chứng: docs/validation/2026-11-13-viewport-point-recovery-draft.md.

- Box và Sphere nhập trực tiếp: với các fixture Box 10 20 30 và Sphere 5 đã kiểm, ứng dụng giữ lệnh để tự thử lại sau khi người dùng đồng ý xử lý thiếu bộ nhớ; nếu sửa lệnh trong lúc chờ thì dừng trước khi xóa Undo. Fixture giới hạn managed xác nhận thu hồi Undo cũ nhất, thể tích và Undo; desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: docs/validation/2026-11-12-memory-recovery-choice.md.

## Box

- Box hai góc đáy: trong các fixture đã kiểm, sau khi người dùng đồng ý, ứng dụng giữ hai góc và chiều cao để thử lại khi thiếu bộ nhớ. Chiều cao số, `Height=` và điểm viewport tạo đúng thể tích, Undo đạt; nếu vẫn không đủ thì bản vẽ, các góc và Redo được giữ. Các mode khác, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Box Cube, Center, 3Point và Vertical: trong các fixture đã kiểm, ứng dụng giữ thông số để thử lại sau đồng ý khi thiếu bộ nhớ; nếu chiều rộng đổi trong lúc chờ thì dừng trước khi xóa Undo. Fixture Center thu hồi được mesh lịch sử trong giới hạn managed; thể tích và Undo đạt. Mọi hình học, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

## Sphere FitPoints

- Sphere FitPoints nhập điểm trực tiếp: trong fixture áp lực managed đã kiểm, điểm nhập bằng tọa độ hoặc viewport được giữ để tự thử lại sau khi người dùng đồng ý; đạt giới hạn số điểm được từ chối riêng, không đề nghị xóa Undo. Chưa kiểm RAM thật hay desktop. Bằng chứng: docs/validation/2026-11-13-sphere-fit-selection-memory.md#direct-fitpoints-input-and-point-limit.

- Sphere FitPoints nạp lựa chọn NativeBrep: trong các fixture áp lực managed đã kiểm, sau đồng ý ứng dụng thử lại và chỉ bỏ Undo cũ nhất khi cần; nếu lựa chọn hoặc dòng lệnh đổi thì dừng trước khi xóa. Redo được giữ trong các nhánh phục hồi và cạn Undo đã kiểm. Chưa kiểm RAM thật hoặc desktop. Bằng chứng: docs/validation/2026-11-13-sphere-fit-selection-memory.md.

- Sphere FitPoints: trong mẫu đã lưu/mở, tám đỉnh nguồn NativeBrep và bốn điểm được lấy cùng placement, tạo cầu đúng tâm/bán kính với Undo/Redo. Fixture riêng có nguồn lỗi sau nguồn hợp lệ hoặc thiếu bộ nhớ mô phỏng giữ phiên, bản vẽ và Redo; không suy rộng sang mọi nguồn, desktop hay RAM thật. Bằng chứng: docs/validation/2026-11-06-sphere-fit-source-vertices.md#nativebrep-source-vertices-implemented-2026-11-13.

- Sphere FitPoints: trong fixture CMD đã kiểm, sau khi người dùng đồng ý, thử lại giữ các điểm khi thiếu bộ nhớ; nếu danh sách điểm thay đổi trong lúc chờ thì từ chối trước khi xóa Undo. Fixture năm điểm thu hồi mesh lịch sử trong giới hạn managed và tạo cầu đúng thể tích, Undo đạt; mọi tập điểm, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

## Sphere theo điểm, bán kính hoặc đường dẫn

- Sphere `LAMYNUS-SOLID-014`: với các cách hoàn tất đã kiểm thử (mặc định, 2Point, 3Point, 4Point, FitPoints và Tangent/AroundCurve trên một đường thẳng), khi commit bị từ chối vì thiếu bộ nhớ, giữ lời nhắc và dữ liệu đã nhập để thử lại; document và Redo không đổi. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-06; không xác nhận hành vi Matrix gốc. Mười một trường hợp áp lực: `docs/validation/2026-11-06-sphere-admission-retry.md`; Tangent/AroundCurve với nguồn khác và desktop chưa kiểm.

- Sphere khôi phục bộ nhớ: trong fixture CMD tạo cầu bằng tâm và bán kính số, sau khi người dùng đồng ý, lệnh được thử lại và chỉ xóa Undo cũ nhất khi vẫn cần; nếu không thành công thì giữ tâm, bản vẽ và Redo. Fixture managed 64 MiB xác nhận bỏ một bước chứa mesh lịch sử giải phóng đủ để tạo cầu đúng tâm và thể tích; phiên hoặc controller thay mới bị từ chối. Các mode khác, desktop và áp lực RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere chọn điểm bán kính: trong các fixture handler đã kiểm, nếu thiếu bộ nhớ sau khi chọn tâm và điểm bán kính, điểm được giữ để tự thử lại sau khi người dùng đồng ý; kết quả có tâm, thể tích và Undo đúng. Một fixture managed giải phóng được mesh lịch sử; click chuột desktop, mọi snap và mode khác chưa được chứng minh. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere hai điểm: trong các fixture đã kiểm, sau khi người dùng đồng ý, thử lại giữ đầu mút thứ hai hoặc đường kính số đã nhập khi thiếu bộ nhớ; tâm, thể tích và Undo đúng. Một fixture managed xác nhận thu hồi mesh lịch sử cho đường điểm. Desktop, mọi mặt phẳng và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere ba và bốn điểm: trong các fixture handler đã kiểm, sau khi người dùng đồng ý, thử lại giữ các điểm đã chọn; tâm, thể tích và Undo đúng. Fixture bốn điểm thu hồi được mesh lịch sử trong giới hạn managed; click desktop, mọi hình học và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere Vertical, AroundCurve và Tangent: trong fixture đã kiểm, sau đồng ý, thử lại giữ tâm hoặc nguồn và hướng với bán kính số hoặc điểm chọn; kết quả đúng tâm, thể tích và Undo. AroundCurve trên đường thẳng thu hồi được mesh lịch sử trong giới hạn managed; nguồn cong khác, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere Radius/Diameter: trong các fixture Center, TwoPoint và Tangent đã kiểm, giá trị `Radius=` hoặc `Diameter=` được giữ để thử lại sau đồng ý khi thiếu bộ nhớ; nếu giá trị nhập đổi trong lúc chờ thì từ chối trước khi xóa Undo. Kết quả kiểm đúng tâm, thể tích và Undo; mọi mode, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- Sphere tọa độ điểm cuối: trong các fixture Center, TwoPoint, ThreePoint và FourPoint đã kiểm, tọa độ dạng `x,y,z` được giữ để thử lại sau đồng ý khi thiếu bộ nhớ; kết quả đúng tâm, thể tích và Undo. Fixture FourPoint thu hồi mesh lịch sử trong giới hạn managed; dạng tọa độ khác, mọi mặt phẳng, desktop và RAM vật lý chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.
