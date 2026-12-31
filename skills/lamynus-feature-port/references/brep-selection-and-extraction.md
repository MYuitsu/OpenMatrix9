# Chọn và trích hình học từ BRep

## DupEdge

- `DupEdge` với view trụ/cung thô đã kiểm: khi điểm nguồn lệch vị trí bấm trên màn hình, lệnh dựng view nguồn và yêu cầu chọn lại; nếu view tạm vẫn không đủ chính xác thì từ chối, giữ bản vẽ và Redo. Không suy rộng sang mọi hình học, camera hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-dupedge-rigid-screen-verification.md`.

- `DupEdge` NativeBrep: trong các fixture thiếu bộ nhớ dựng view cạnh đã kiểm, sau khi người dùng đồng ý ứng dụng thử lại và chỉ xóa Undo cũ nhất khi cần; nếu lựa chọn thay đổi thì dừng trước khi xóa. Giữ bản vẽ và Redo trong các nhánh đã kiểm; không suy rộng sang mọi lỗi cấp phát hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-dupedge-native-gap.md#native-source-view-memory-recovery`.

- `DupEdge` (`LAMYNUS-CURVE-040`): với các trường hợp đã kiểm thử, nếu cạnh sau lưu/mở mơ hồ hoặc không xác minh được với nguồn thì từ chối, giữ bản vẽ và Redo; nhiều cạnh hợp lệ được tạo trong một giao dịch Undo/Redo. Với fixture v4 đã kiểm, nếu đối chiếu đoạn hiển thị báo không có cạnh nguồn trong dung sai, dựng view nguồn trên worker rồi yêu cầu chọn lại; hủy hoặc kết quả cũ không được làm đổi document/Redo. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-11; không xác nhận hành vi Matrix gốc. Đây là phạm vi fixture đã kiểm, desktop chưa xác nhận; chi tiết và giới hạn: `docs/validation/2026-11-10-dupedge-source-first-slice.md`.

- `DupEdge` với view nguồn tạm: trong fixture đổi tên đối tượng đã kiểm, từ chối sửa tên và yêu cầu hoàn tất hoặc hủy DupEdge; document và Redo giữ nguyên. Sau khi hủy, sửa tên và Undo/Redo hoạt động. Người dùng duyệt ghi quy tắc Lamynus; không suy rộng sang mọi loại sửa hoặc hành vi Matrix gốc. Bằng chứng: `docs/validation/2026-11-10-dupedge-source-first-slice.md`.

- `DupEdge` placement: với fixture hộp và trụ scale/shear đã kiểm sau lưu/mở, chọn cạnh nguồn đúng và giữ placement cùng Undo/Redo; nếu không xác minh được thì từ chối và giữ Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi hình học, phép biến đổi hay desktop. Bằng chứng: `docs/validation/2026-11-12-dupedge-affine-placement.md`.

- `DupEdge` view thô với placement: trong fixture trụ scale/shear đã kiểm, nếu điểm nguồn không khớp vị trí chọn trên màn hình thì dựng view nguồn mịn hơn và yêu cầu chọn lại; hủy hoặc worker bận giữ bản vẽ và Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi view hoặc hình học. Bằng chứng: `docs/validation/2026-11-12-dupedge-affine-placement.md#coarse-affine-view-recovery`.

## DupBorder

- `DupBorder` với NativeBrep: fixture vỏ trụ sau lưu/mở tạo hai biên nguồn, giữ placement và Undo/Redo; chọn cùng mặt phẳng tạo trong một giao dịch. Nguồn lỗi hoặc áp lực bộ nhớ mô phỏng giữ bản vẽ và Redo. Không suy rộng sang mọi tệp nhập hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-dupborder-native-brep.md`.

- `DupBorder` (`LAMYNUS-CURVE-039`): các đường biên tạo từ một lần gọi lệnh được commit cùng giao dịch; một lần Undo thu hồi toàn bộ kết quả và Redo khôi phục chúng. Người dùng duyệt ghi quy tắc 2026-11-06; đây là hành vi Lamynus đã kiểm thử, không xác nhận hành vi Matrix gốc. Fixture surface/B-rep và từ chối theo giới hạn object giữ document/Redo: `docs/validation/2026-11-06-dupborder-source-edges.md`; desktop và các tình huống lỗi khác còn mở.

- `DupBorder` mặt NURBS riêng: trong fixture sau lưu/mở đã kiểm, bốn biên giữ placement tịnh tiến hoặc scale/shear của mặt, Undo/Redo đạt và từ chối do giới hạn object giữ Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi mặt, placement hoặc hành vi Matrix gốc. Bằng chứng: `docs/validation/2026-11-12-dupborder-surface-placement.md`.

- `DupBorder` mặt kín: trong fixture đã kiểm, mặt trụ kín và mặt tuần hoàn được chứng thực tạo hai biên thực, không tạo seam nội bộ; mặt nửa miền giữ bốn biên, còn mặt kín không biên hoặc tuần hoàn không xác minh được bị từ chối an toàn. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi mặt hay hành vi Matrix gốc. Bằng chứng: `docs/validation/2026-11-12-dupborder-closed-surface.md`.

## ExtractIsocurve

- Với ExtractIsocurve trên mặt phẳng đã kiểm, nếu dòng tham số đổi trong lúc chờ phục hồi thiếu bộ nhớ, thử lại dừng trước khi xóa Undo, giữ bản vẽ, phiên và nội dung mới. Chưa kiểm RAM thật hoặc hộp thoại desktop. Bằng chứng: docs/validation/2026-11-13-isocurve-recovery-changed-draft.md.

- Với fixture B-rep có lỗ tròn đã kiểm, ExtractIsocurve có thể dùng điểm chọn viewport khi tia và witness xác minh cùng một mặt nguồn; điểm trong lỗ và witness sai mặt bị từ chối. Chọn không có điểm viewport vẫn dùng kiểm tra thận trọng. Không suy rộng sang mọi topology hoặc desktop. Bằng chứng: docs/validation/2026-11-13-circular-hole-source-ray.md.

- `ExtractIsocurve` với NativeBrep: trong fixture hộp hoặc trụ sau lưu/mở đã kiểm, chọn mặt từ viewport tạo đường giữ placement và Undo/Redo; nguồn hoặc lựa chọn thay đổi bị từ chối. Người dùng duyệt ghi phạm vi này; không suy rộng sang mọi hình học, tệp nhập hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-native-picked-isocurve.md`.

- `ExtractIsocurve`: với fixture mặt phẳng có lỗ đã lưu/mở, khi chọn mặt không có tia viewport, tam giác hiển thị sai phủ qua lỗ bị từ chối; bản vẽ và Redo được giữ. Người dùng duyệt ghi đúng phạm vi đã kiểm; không suy rộng sang mọi trim, mặt cong hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-large-trim-boundary-commands.md#bounded-planar-hole-display-check`.

- `ExtractIsocurve`: trong fixture mặt phẳng sau lưu/mở đã kiểm, đường tạo ra giữ placement tịnh tiến hoặc scale/shear của mặt và Undo/Redo đạt. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mặt khác, các lệnh khác hay hành vi Matrix gốc. Bằng chứng: `docs/validation/2026-11-12-extract-isocurve-placement.md`.

- `ExtractIsocurve` với trim nhiều cạnh: trong các fixture đã lưu/mở, mặt phẳng hoặc trụ có lỗ với tổng 1.024 cạnh cho đường đúng theo biên và lỗ, Undo/Redo đạt; mẫu 1.025 cạnh bị từ chối, giữ phiên lệnh, bản vẽ và Redo. Người dùng duyệt ghi đúng phạm vi đã kiểm; không suy rộng sang mọi trim hay desktop. Bằng chứng: `docs/validation/2026-11-13-large-trim-boundary-commands.md#extractisocurve-up-to-1024-edges`.

- `ExtractIsocurve` với mặt B-rep đã chọn: trong fixture hộp đã lưu/mở và hoán đổi thứ tự mặt đã kiểm, CMD/menu trích đường trên đúng mặt được chọn và Undo/Redo đạt; mặt không xác minh được hoặc lựa chọn đã đổi bị từ chối. Người dùng duyệt ghi đúng phạm vi đã kiểm; không suy rộng sang mọi hình học hay desktop. Bằng chứng: `docs/validation/2026-11-13-large-trim-boundary-commands.md#picked-face-of-a-multi-face-b-rep`.

## ExtractWireframe

- `ExtractWireframe`: với một Box OCCT gốc đã chứng thực và remesh có isocurve trong scene, lệnh qua CMD hoặc menu tạo 12 cạnh nguồn và 12 isocurve nguồn; hai mức deflection và Undo/Redo đã được kiểm. Người dùng duyệt ghi phạm vi này; chưa suy rộng sang hình học khác, desktop hoặc GPU. Bằng chứng: `docs/validation/2026-11-13-extractwire-remesh-wires.md`.

- ExtractWireframe sau remesh: với fixture Box đã kiểm, menu và CMD tạo cả cạnh nguồn và isocurve đang hiển thị trong scene, giữ Undo/Redo. Người dùng duyệt ghi phạm vi đã kiểm ngày 2026-11-13; không suy rộng sang mọi hình học, topology hay desktop. Bằng chứng: `docs/validation/2026-11-13-extractwire-remesh-wires.md`.

- ExtractWireframe và isocurve hiển thị: trong fixture mặt phẳng và trụ NURBS riêng không trim đã lưu/mở, scene và lệnh dùng cùng tham số knot bên trong hoặc điểm giữa theo mật độ mặc định 1; các đường trích giữ placement và Undo/Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-13; chưa xác nhận desktop, mật độ nhập 3DM khác mặc định hay mọi mặt. Bằng chứng: `docs/validation/2026-11-13-union-surface-wire-default.md`.

- ExtractWireframe: trong fixture đã kiểm, hai hộp sau lưu/mở được trích trong một giao dịch Undo/Redo; với cầu, hai cạnh cực OCCT đánh dấu suy biến được bỏ qua và seam nguồn được giữ. Fixture hộp–cầu và compound cũng hoàn tất trong một giao dịch; từ chối thiếu bộ nhớ giữ bản vẽ và Redo. Người dùng duyệt cập nhật phạm vi này ngày 2026-11-12; không suy rộng sang mọi topology hay hành vi Matrix gốc. Bằng chứng: `docs/validation/2026-11-12-extractwire-degenerate-poles.md`.

- ExtractWireframe placement: trong fixture đã kiểm sau lưu/mở, cạnh hộp có scale, shear hoặc phản chiếu kết hợp scale giữ placement và hình học; fixture hộp cùng vỏ trụ scale/shear, và cầu scale, có Undo/Redo. Người dùng duyệt ghi phạm vi này ngày 2026-11-12; không suy rộng sang mọi phép biến đổi hoặc topology. Bằng chứng: `docs/validation/2026-11-12-extractwire-affine-placement.md`.

- ExtractWireframe khôi phục khi thiếu bộ nhớ: với đường CMD và các fixture đã kiểm, sau khi người dùng đồng ý, thử lại trước; nếu vẫn thiếu thì xóa lần lượt Undo cũ nhất và thử lại sau mỗi lần, dừng khi thành công hoặc hết Undo. Nếu vẫn thất bại thì bản vẽ và Redo được giữ. Một fixture giới hạn managed 32 MiB xác nhận bỏ một bước chứa mesh chỉ còn trong lịch sử giải phóng đủ dung lượng khi áp lực mô phỏng vẫn giữ; RAM vật lý, desktop và các lệnh khác chưa kiểm. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- ExtractWireframe cấp phát danh sách cạnh/kết quả: trong các kiểm tra đã thực hiện, lỗi allocator được nhận diện là thiếu bộ nhớ để áp dụng luồng thử lại sau đồng ý; số lượng hoặc kích thước vượt giới hạn biểu diễn bị từ chối riêng. Chưa ép lỗi allocator xuyên suốt lệnh desktop; lỗi ở mô-đun khác hoặc qua adapter native chưa được chứng nhận. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

- ExtractWireframe dựng đường biên mặt NURBS: trong kiểm tra ở mức bộ tính, cấp phát hàng cơ sở, điểm, trọng số và bản sao knot bị từ chối được báo là thiếu bộ nhớ để lệnh dùng luồng thử lại sau đồng ý; kích thước không biểu diễn được bị từ chối riêng. Chưa gây lỗi allocator xuyên suốt desktop hoặc chứng nhận mọi cấp phát/native. Người dùng duyệt ghi phạm vi này ngày 2026-11-12. Bằng chứng: `docs/validation/2026-11-12-memory-recovery-choice.md`.

## Phục hồi khi đổi lựa chọn hoặc dòng lệnh

- Trong các fixture đã kiểm, phục hồi ExtractWireframe hoặc bắt đầu ExtractIsocurve dừng trước khi xóa Undo nếu lựa chọn đối tượng đã đổi rồi trở lại như cũ; document và Undo/Redo được giữ. Một fixture worker Isocurve kiểm hủy, chờ cờ hoạt động tắt và dự phòng managed không cao hơn ban đầu; native peak, RAM thật và desktop chưa kiểm. Bằng chứng: docs/validation/2026-11-13-recovery-selection-revision.md.

- Trong fixture ExtractWireframe đã kiểm, phục hồi thiếu bộ nhớ dừng trước khi xóa Undo nếu dòng lệnh đã thay đổi; DupBorder dùng chung kiểm tra này. Chưa kiểm riêng DupBorder trên desktop hoặc hết RAM thật. Bằng chứng: docs/validation/2026-11-13-wire-recovery-changed-draft.md.

## PipeChain, Fillet Edge, Sphere AroundCurve và Length

- `PipeChain`: trong fixture hộp sau lưu/mở đã kiểm, cạnh hiển thị chứa các đoạn thuộc những cạnh nguồn khác nhau bị từ chối; bản vẽ và Redo được giữ. Người dùng duyệt ghi phạm vi này; không suy rộng sang mọi hình học hoặc desktop. Bằng chứng: `docs/validation/2026-11-11-pipechain-reopened-edge.md#mixed-displayed-edge-after-reopen--2026-11-12`.

- `Fillet Edge`: trong fixture hộp sau lưu/mở đã kiểm, cạnh hiển thị chứa các đoạn thuộc những cạnh nguồn khác nhau bị từ chối ở đường chọn và nhập số; bản vẽ và Redo được giữ. Người dùng duyệt ghi phạm vi này; không suy rộng sang mọi hình học hoặc desktop. Bằng chứng: `docs/validation/2026-11-11-fillet-reopened-edge-regression.md#mixed-displayed-edge-after-reopen--2026-11-12`.

- `Sphere AroundCurve`: trong fixture hộp sau lưu/mở đã kiểm, cạnh hiển thị chứa các đoạn thuộc những cạnh nguồn khác nhau bị từ chối ở đường chọn và `Path=`; bản vẽ và Redo được giữ. Người dùng duyệt ghi phạm vi này; không suy rộng sang mọi hình học hoặc desktop. Bằng chứng: `docs/validation/2026-11-11-sphere-aroundcurve-reopened-regression.md#mixed-displayed-edge-after-reopen--2026-11-12`.

- Length đo cạnh B-rep: trong fixture đã kiểm, nếu không xác minh được cạnh hiển thị với cạnh nguồn thì từ chối đo; bản vẽ và Redo được giữ. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-11; không suy rộng sang mọi B-rep hoặc hành vi Matrix gốc. Bằng chứng và giới hạn: `docs/validation/2026-11-11-length-reopened-edge.md`.

## Shell, Surface Snap và Extract Surface

- Shell `LAMYNUS-SOLID-029`: trong các fixture đã kiểm, xác minh mặt chọn với nguồn trước khi tạo lỗ; nếu không xác minh được thì từ chối, giữ bản vẽ và Redo. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-11; không suy rộng sang mọi B-rep hoặc hành vi Matrix gốc. Bằng chứng và giới hạn: `docs/validation/2026-11-11-shell-reopened-face.md`.

- Surface Snap: trong các fixture đã kiểm, nếu tam giác hiển thị không xác minh được với mặt nguồn thì từ chối ứng viên, tránh snap sang mặt khác. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-11; không suy rộng sang mọi B-rep hoặc hành vi Matrix gốc. Bằng chứng và giới hạn: `docs/validation/2026-11-11-surface-snap-reopened-face-regression.md`.

- Surface Snap trên mặt trim nhiều cạnh: trong fixture mặt phẳng 712/1.024 cạnh và trụ 1.024 cạnh sau lưu/mở, snap nhận vùng vật liệu và không nhận lỗ; Line và Undo/Redo đạt trong tương tác mô phỏng. Người dùng duyệt ghi phạm vi đã kiểm; không suy rộng sang mọi trim hoặc desktop. Bằng chứng: `docs/validation/2026-11-13-large-trim-support.md#surface-snap-on-1024-edge-trim-material`.

- Extract Surface: trong các fixture đã kiểm, nếu tam giác hiển thị của mặt được chọn không khớp mặt nguồn thì từ chối, giữ bản vẽ và Redo. Người dùng duyệt ghi quy tắc Lamynus ngày 2026-11-11; không suy rộng sang mọi B-rep hoặc hành vi Matrix gốc. Bằng chứng và giới hạn: `docs/validation/2026-11-11-extractsurface-reopened-face.md`.

- Extract Surface `LAMYNUS-SOLID-006`: [solid-prompt-contract](solid-prompt-contract.md). Chọn nhiều mặt BRep trên một hoặc nhiều nguồn; Copy=No tách mặt, Copy=Yes giữ nguồn; Undo/commit nguyên tử; người dùng duyệt lưu 2026-10-28.
