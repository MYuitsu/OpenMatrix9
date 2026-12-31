# Gem Springs — chọn mặt và đá

Manual Matrix 8 Book 2 tr. 233 mô tả mở Gem Springs, đưa mặt và nhóm đá vào
hai ô của builder, rồi chỉnh và Enter. Form `frmBuilderGemSprings` có trong
inventory native; chưa khôi phục solver gốc hay đối chiếu tương tác với Matrix.

LAMYNUS mở phiên khi chưa chọn đối tượng, có ô hình Surface và Gems, chọn mặt NURBS
trong viewport và lần lượt chọn/bỏ chọn đá; Enter hoặc Done hoàn tất chọn đá,
Enter tiếp theo Apply. Có thể chọn đá trước qua `_gvGemSprings _Gems`; chọn
lại mặt trong lúc chọn đá giữ nhóm đã chọn. Nguồn mặt và từng viên được kiểm
stamp trước khi dựng lại preview hoặc Apply. Preview trên NURBS trim từ chối
tâm viên được chiếu vào lỗ hoặc ngoài mặt. Apply một transaction; nếu viên có
liên kết bố trí hoặc thuộc feature Pavé trên mặt, sự thay đổi phát cảnh báo vì
recipe đó chưa được cập nhật bởi Springs. Nút Apply của bảng giữ cảnh báo này
trên status thay vì ghi đè bằng thông báo thành công; vị trí status trên desktop
chưa được kiểm trực quan.

Windows, `CARGO_TARGET_DIR=L:/lamynus-target`, `-j 2`: `cargo test -p lamynus-app
--no-default-features --test gem_pave_panel -- --test-threads=2` đạt 24/24.
Fixture controller kiểm mở từ menu/CMD, chọn trước/sau, toggle, đổi mặt khi
chọn, stale, trim, cảnh báo link, preview và Undo. Fixture egui mô phỏng bấm
viewport chọn một mặt và hai viên; không chứng minh thao tác desktop/GPU.
Tâm viên trong preview hiện có tay nắm kéo; viên được kéo khóa vị trí, các viên
không khóa tiếp tục giãn, và Ctrl-click tâm đổi trạng thái khóa. Khi khóa,
khung hiển thị đường girdle vàng theo hình đá. Bản vẽ chỉ thay đổi khi Apply. Tay nắm dùng tia nhìn
cắt mặt phẳng tiếp tuyến tại viên, sau đó chiếu về NURBS nguồn; đây là phép gần
đúng trên mặt cong và bộ tìm điểm gần nhất có lấy mẫu. Nguồn thay đổi trước khi
kéo, khóa hoặc Apply bị từ chối.

Giữ Shift và kéo trên girdle để đổi cỡ một viên trong preview; chiều dài, rộng,
chiều sâu và profile tùy chỉnh được scale cùng tỷ lệ. LAMYNUS lấy tỷ lệ kéo từ
khoảng cách trên màn hình, chưa chứng minh cảm giác hay phép đo giống Matrix9
trong mọi góc nhìn. Kích thước không hợp lệ hoặc không đạt sau giới hạn solver
bị từ chối mà giữ phiên trước đó. Fixture kiểm cả Resize tổng thể khác 1, kích
thước viên lân cận, mesh sau Apply, Undo và kéo Shift giả lập trong viewport.
Khi hai tâm trùng nhau, solver LAMYNUS dùng trục X của viên đầu để xác định hướng
tách; fixture lõi kiểm viên khóa giữ vị trí và viên còn lại dịch ra. Đây là
lựa chọn LAMYNUS xác định, chưa đối chiếu thuật toán gốc.

Sau thay đổi tay nắm, bộ `lamynus-core --test gem_pave` đạt 14/14 và bộ panel
`--no-default-features` đạt 26/26. Fixture egui đã kéo, Ctrl-click mở khóa, Shift kéo girdle và
xác nhận document không đổi trước Apply; fixture controller kiểm viên lân cận,
khóa/mở khóa và Undo. Chưa nghiệm thu chuột thật hoặc so solver với Matrix.
Với OCCT, lọc `springs_` sau thêm Shift kéo đạt 8/8 fixture; mặt nguồn trong
các fixture vẫn là NURBS. Bộ Gem Placement trước thay đổi Shift kéo đạt 116/116.
Audit nguồn công khai không báo lỗi.

Alt-click mặt NURBS thêm viên vào preview; LAMYNUS dùng thông số của viên gần nhất
làm mẫu, chưa xác nhận cách Matrix chọn cỡ. Alt-click tâm xóa viên khỏi preview.
Viên mới, viên xóa và viên chỉnh được ghi trong cùng transaction Apply và hoàn
tác trong một bước. Cancel không sửa bản vẽ; nguồn đổi sau preview bị từ chối.
Chưa cho xóa viên có liên kết curve/surface vì chưa cập nhật an toàn recipe đó.
Với recipe Pavé NURBS hợp lệ, Apply xóa viên cùng cặp ID/UV trong recipe; số
lượng Manual được giảm tương ứng, recipe cuối cùng được xóa khi không còn viên.
Một transaction giữ Undo/Redo. Chọn lại Auto Pavé và tạo lại lưới có thể sinh
thêm viên theo các tham số fill, khác với Refresh các UV còn lại. Viên gốc được ẩn khỏi presentation
trong phiên preview và hiện lại khi Cancel hoặc chọn lại; kiểm tra này dùng
snapshot, chưa kiểm hiển thị GPU thực tế.

Khi mặt Springs là chính mặt sở hữu recipe Pavé, Apply cập nhật UV của viên
còn lại theo tâm preview được chiếu về NURBS nguồn, nếu điểm cách nguồn không
quá dung sai bản vẽ và nằm trong trim. Cỡ lấy từ GemRecord khi Refresh. Fixture
di chuyển và đổi cỡ một viên, xóa viên khác, kiểm Undo/Redo, lưu/mở `.lamx` và
Refresh bằng đá mesh; không chứng minh lưu/mở B-rep. Với trường hợp cùng mặt,
frame tương đối của viên được lưu riêng trên viên và dùng khi Refresh; frame
tham chiếu cũ bị từ chối nếu viên đã đổi placement qua lệnh khác. Fixture kiểm
góc xoay, mặt trim đảo, lưu/mở, dịch và xoay mặt phẳng, và Refresh hai lần.
Một fixture mặt NURBS bậc hai thay đổi độ cong kiểm frame tương đối theo đạo
hàm mặt trong cả hai cấu hình; đây không chứng minh mọi biến dạng mặt cong.
Record frame được kiểm schema, phiên bản, định danh và ma trận khi đọc bản vẽ.
Viên lệch mặt quá
dung sai hoặc thuộc recipe của mặt khác chưa được đồng bộ UV và frame; cảnh báo
link vẫn hiển thị. Chưa kiểm biến dạng mặt cong tổng quát hoặc nhập/xuất 3DM.

Copy/Paste `.lamx` nhận nhóm Pavé khi lựa chọn có đủ mặt, toàn bộ viên và các
curve nguồn được recipe tham chiếu; khi Paste các ID mặt, viên, curve và frame
được cấp mới đồng bộ. Chọn thiếu nguồn bị từ chối. Job Bag từ một viên có
frame tự gom mặt, các viên còn lại và curve nguồn. Fixture kiểm thiếu nguồn,
Copy/Paste, Refresh, Undo và dependency closure với đá mesh; chưa kiểm GUI,
B-rep hoặc Paste qua clipboard 3DM. Một viên Pavé cũ không có frame riêng vẫn
được Copy như đá độc lập; Job Bag tìm recipe sở hữu ngược cả với viên cũ chưa
có frame. Nếu một recipe Pavé trong bản vẽ không đọc được, Job Bag có chọn đá
bị từ chối vì chưa thể loại trừ recipe đó là chủ sở hữu. Kiểm tra này quét các
recipe Pavé trong bản vẽ và có thể ngăn lưu một đá không liên quan cho tới khi
recipe lỗi được sửa.
Fixture nhóm này đạt trong cấu hình không OCCT và OCCT; bộ `clipboard_lamynus`
không OCCT đạt 21 bài, 2 bài ignored.

Trước khi xóa trong preview và ngay trước Apply, LAMYNUS kiểm lại liên kết viên và
mọi recipe Pavé trong bản vẽ, đối chiếu stamp các recipe sở hữu viên. Nếu một recipe Pavé không đọc được, thao tác xóa
bị từ chối vì không thể xác định viên có thuộc recipe đó hay không. Fixture thêm
recipe tham chiếu viên sau preview kiểm Apply bị từ chối, giữ document, Undo và
phiên chỉnh; fixture khác kiểm recipe sai cấu trúc. Đây là guard toàn bộ bản vẽ,
có thể ngăn xóa một viên không liên quan cho tới khi sửa recipe hỏng.

Khi có OCCT, tia nhìn được giao với NURBS nguồn và kiểm UV theo trim; bản không
OCCT chỉ nhận điểm từ lưới hiển thị nếu điểm chiếu lên nguồn nằm trên tia trong
dung sai bản vẽ. Bản không OCCT có thể từ chối điểm trên mặt cong khi lưới hiển
thị chưa đủ sát. Bộ panel không OCCT đạt 39/39, bộ core Pavé đạt 15/15; lọc
`springs_` với OCCT đạt 18/18; fixture snapshot ẩn/hiện đạt 1/1. Fixture xóa viên Pavé kiểm
Undo/Redo, lưu/mở `.lamx` và Refresh viên còn lại trong cả hai cấu hình. Các fixture egui mô phỏng Alt
thêm/xóa, chưa phải kiểm thử chuột desktop. Audit nguồn công khai và kiểm tra
whitespace cho các tệp thay đổi không báo lỗi.

Chưa có picking mặt B-rep, clearance toàn girdle, đồng bộ recipe link/Pavé,
solver Matrix hay nghiệm thu dock trái/phải/nổi bằng chuột thật. Phép chiếu
NURBS hiện lấy mẫu và kiểm tâm, không bảo đảm toàn cục hoặc toàn bộ đường bao.
