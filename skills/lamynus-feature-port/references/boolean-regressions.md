# Boolean và placement của BRep

## Boolean Builder và Boolean Two Objects

- Boolean Builder mesh preview: compute on a cancellable host worker, allow cutter selection while pending, and let Enter promote an in-flight valid result to one undoable commit. Verified headless scope and limits: `docs/validation/2026-11-17-boolean-preview-cache.md#host-worker-for-mesh-preview`. User approved recording on 2026-11-17.

- Boolean Two Objects trong MatrixApp: năm chế độ preview tính trên worker; khi preview mới bị stale hoặc thiếu quota, preview cũ được giữ. Fixture hộp kiểm XOR, preview rỗng, commit và Undo/Redo; người dùng duyệt ghi phạm vi đã kiểm. Chưa suy rộng sang mọi topology hoặc desktop/GPU. Bằng chứng: `docs/validation/2026-11-14-boolean-two-ui-worker.md`.

- Text và Boolean Two Objects `LAMYNUS-SOLID-008/004`: [solid-prompt-contract](solid-prompt-contract.md). Text/Height; Boolean chọn hai BRep, preview năm kết quả và ẩn tạm đầu vào, Next/nhấp viewport, Enter xác nhận, DeleteInput No/Yes; người dùng duyệt lưu 2026-10-28.

- Boolean Two Objects: với fixture hai hộp có cùng placement scale, shear hoặc phản chiếu sau lưu/mở, năm preview có thể tích đúng, commit Union giữ placement và Undo/Redo; nét preview Union tại vị trí thế giới đã kiểm bằng egui. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; chưa suy rộng sang mọi mode commit hoặc desktop. Bằng chứng: `docs/validation/2026-11-12-boolean-common-affine-union.md`.

## Union và compound

- Boolean Union `LAMYNUS-SOLID-003`: [solid-prompt-contract](solid-prompt-contract.md). Chọn ít nhất hai BRep, `DeleteInput` mặc định No, Undo/Cancel không tạo transaction; người dùng duyệt lưu 2026-10-28.

- Compound B-rep: với fixture hai khối rời đã kiểm, tịnh tiến, scale và phản chiếu giữ cả hai khối; Union sau lưu/mở với một khối thứ ba giữ đủ kết quả và Undo/Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; chưa suy rộng sang compound hỗn hợp hoặc model nhập. Bằng chứng: `docs/validation/2026-11-12-transform-compound-preservation.md`.

- Boolean Union: có thể dùng hộp giải tích tạm khi chứng thực chặt nguồn là hộp spline thẳng trục. Fixture cầu–hộp đã lưu/mở qua Union và Boolean Two Objects Union cho thể tích giải tích, khối kín và Undo/Redo ở hai cấu hình hiển thị; nguồn không chứng thực giữ đường xử lý hiện tại. Người dùng duyệt ghi phạm vi này ngày 2026-11-13; không suy rộng sang mọi khối hay kết quả Boolean. Bằng chứng: `docs/validation/2026-11-13-union-surface-wire-default.md`.

- Boolean Union: trong fixture nguồn đã scale không đều rồi lưu/mở, nếu kiểm tra OCCT xác định kết quả lỗi thì lệnh từ chối và giữ document cùng Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; kiểm tra không sửa hình học, có thể từ chối hình hợp lệ và chưa bao phủ mọi đường Boolean. Bằng chứng: `docs/validation/2026-11-12-boolean-two-placed-source.md`.

- Boolean Union: với fixture hai hộp có cùng placement scale, shear hoặc phản chiếu đã kiểm, phép hợp giữ placement chung và Undo/Redo; kết quả lưu/mở dùng tiếp được với một Union cùng placement. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang placement khác nhau hoặc mọi loại hình học. Bằng chứng: `docs/validation/2026-11-12-boolean-common-affine-union.md`.

## Difference, Intersection và Split

- Boolean Difference `LAMYNUS-SOLID-001`: [solid-prompt-contract](solid-prompt-contract.md). Chọn và hợp nhóm target/cutter, `DeleteInput` mặc định No, Undo/Cancel không tạo transaction; người dùng duyệt lưu 2026-10-28.

- Boolean Intersection `LAMYNUS-SOLID-002`: [solid-prompt-contract](solid-prompt-contract.md). Chọn hai nhóm BRep, hợp từng nhóm rồi lấy giao; `DeleteInput` mặc định No; người dùng duyệt lưu 2026-10-28.

- Boolean Split `SolidBooleanSplit`: [solid-prompt-contract](solid-prompt-contract.md). Chọn hai tập BRep, cho phép trùng đầu vào, tạo các phần riêng; `DeleteInput` mặc định No; người dùng duyệt lưu 2026-10-28.

- Difference, Intersection và Split: trong fixture đã kiểm, các input cùng placement scale, shear hoặc phản chiếu tạo output giữ placement và Undo/Redo; fixture placement khác nhau bị từ chối và giữ Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi hình học hoặc desktop. Bằng chứng: `docs/validation/2026-11-12-boolean-common-affine-union.md`.

- Boolean Difference: với fixture cầu–hộp đã bake scale rồi lưu/mở, kết quả rỗng sai bị từ chối khi OCCT phân loại một điểm trong nguồn và ngoài cutter; document và Redo được giữ. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; lấy mẫu không phát hiện mọi kết quả rỗng sai. Bằng chứng: `docs/validation/2026-11-12-boolean-false-empty-witness.md`.

- Boolean Difference nhiều cutter: với fixture đã lưu/mở và cutter rời đã kiểm, kết quả rỗng sai cũng bị từ chối khi có điểm được phân loại trong nguồn và ngoài mọi cutter; document và Redo được giữ. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; kiểm tra lấy mẫu có giới hạn, không chứng nhận mọi kết quả. Bằng chứng: `docs/validation/2026-11-12-boolean-false-empty-witness.md`.

- Boolean Intersection: trong fixture cầu–hộp đã kiểm, kết quả rỗng sai bị từ chối khi OCCT phân loại một điểm nằm trong cả hai khối; document và Redo được giữ. Hai loại fixture giao rỗng thật vẫn trả rỗng. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; lấy mẫu có giới hạn và không sửa nguyên nhân hình học. Bằng chứng: `docs/validation/2026-11-12-intersection-false-empty-witness.md`.

- Boolean Intersection: trong fixture cầu quay–hộp đã kiểm, kết quả sai chứa cả quả cầu bị từ chối khi OCCT phân loại điểm trong kết quả và ngoài một nguồn; document và Redo được giữ. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Lấy mẫu không phát hiện mọi kết quả sai. Bằng chứng: `docs/validation/2026-11-12-intersection-outside-input-witness.md`.

- Boolean Intersection: trong fixture cầu quay–hộp đã kiểm, kết quả thiếu phần giao bị từ chối khi OCCT phân loại điểm trong cả hai nguồn và ngoài kết quả; document và Redo được giữ. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; lấy mẫu có giới hạn không chứng minh các kết quả còn lại chính xác. Bằng chứng: `docs/validation/2026-11-12-intersection-missing-witness.md`.

- Boolean Intersection: với hộp spline thẳng trục vượt qua kiểm tra chặt hình học, trim và topology, phép giao solid có thể dùng hộp giải tích tạm; nguồn không được xác minh giữ đường xử lý hiện tại. Các fixture cầu–hộp đã lưu/mở cho kết quả đúng và Undo/Redo đạt; một số trường hợp gần tâm vẫn bị từ chối an toàn. Người dùng duyệt ghi phạm vi đã kiểm ngày 2026-11-12; không suy rộng sang mọi hình hộp hoặc phép giao. Bằng chứng: `docs/validation/2026-11-12-intersection-certified-box.md`.

## Phép biến đổi và hệ tọa độ chung

- Biến đổi B-rep: trong các fixture đã kiểm, phép quay 90° hoặc 45° tính bằng sin/cos giữ mặt trụ giải tích khi OCCT tái tạo đúng từng hệ số; shear gần đúng không bị làm tròn thành phép quay. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi phép quay hoặc hình học. Bằng chứng: `docs/validation/2026-11-12-boolean-two-placed-source.md`.

- Boolean trong hệ affine chung: với fixture đã kiểm sau lưu/mở, phép quay 90° và tịnh tiến tương đối được xử lý khi OCCT tái tạo đúng placement; cả năm mode Boolean Two cầu–hộp đã commit và Undo/Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; chưa suy rộng sang mọi góc hoặc hình học nhập. Bằng chứng: `docs/validation/2026-11-12-boolean-common-affine-relative-rotation.md`.

- Placement Boolean: trong fixture đã kiểm, scale và shear rất nhỏ bị từ chối nếu OCCT không tái tạo đúng phép biến đổi cứng; phép quay 45° đối chứng vẫn chạy và Undo/Redo đạt. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi phép quay hoặc cho rằng Boolean affine đã được sửa. Bằng chứng: `docs/validation/2026-11-12-boolean-two-placed-source.md`.
