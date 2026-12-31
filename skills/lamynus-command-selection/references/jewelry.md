# Dùng chung khi dựng trang sức trong Lamynus

Áp dụng [quy tắc chọn lệnh](../SKILL.md) một lần cho công việc hiện tại. Nếu đã mở hướng dẫn đúng loại, bỏ qua bước chọn loại. Với bộ nhiều món, chỉ mở thêm hướng dẫn của chi tiết cần phối. Các mã lệnh trong hướng dẫn là từ khóa tra cứu cho Matrix 0.9.26, không phải chuỗi lệnh tự chạy.

## Từ yêu cầu đến lệnh đầu tiên

1. Chốt món, số chiếc, đơn vị, kích thước thành phẩm, phần cần sửa và đầu ra. Tách số ghi rõ khỏi số suy theo tỷ lệ và phần khuất giả định. Dùng cùng một chuẩn kích thước cho các chi tiết trong một hình chiếu đã hiệu chuẩn. Nếu chỉ có ảnh phối cảnh, nêu chuẩn và độ bất định. Đừng chặn bản nháp vì thiếu chi tiết có thể để riêng.
2. Khi làm trực tiếp, theo `lamynus-live`. Đọc `lamynus_state` trước, xác nhận tài liệu, đơn vị, lựa chọn và prompt. Tra `lamynus_menu` bằng cụm ngắn với `limit=3` hoặc dùng ngay `feature` khi đã có ID. Xem summary, first_step, shortcut, tip, steps, options và settings nếu có. Tên trùng thì dùng ID chính xác. Chọn lệnh đáp ứng kiểu hình học và khả năng chỉnh sửa rồi mới so số thao tác.
3. Chọn các ID nguồn theo thứ tự. Dùng `lamynus_dispatch` với `origin=menu`, `lamynus_point` cho điểm và `lamynus_command` cho từng câu trả lời. Xem result.ok và prompt sau mỗi bước. Kiểm một chi tiết trước khi nhân hàng. Không thay tài liệu, tự xóa đường dựng hay tự chạy lại lệnh khi chưa rõ kết quả.
4. Khi chỉ yêu cầu **Curve**, dừng ở đường chuẩn, tiết diện và mốc. Khi **cấm Mesh**, kiểm cả trung gian. Với đá, thử `BuilderGemLoader` ở chế độ BRep được phiên hỗ trợ và kiểm kiểu thực trước khi nhân. Với dây, thử `SolidPipe` hoặc Sweep. Không suy đầu ra từ tên nhóm. Khi **cần History**, giữ cha, kiểm sửa nguồn, Undo và mở lại trên bản thử được phép. Xem [bằng chứng theo phiên](runtime.md).
5. Tách lớp đường dựng, kim loại, đá, chấu, dao và các bộ phận rời. Với đá dùng phân lớp tự động khi có, xác nhận dữ liệu `lamynus.gem`, hình dạng, cỡ, vật liệu và tọa độ thế giới sau sao chép. Kiểm độ kín từng chi tiết dự kiến là khối. Trước Boolean giữ mốc chỉnh sửa, kiểm giao thực, hướng và khả năng hoàn tác. Không dùng Union để ghép các mắt hoặc khớp cần chuyển động.

## Chọn thao tác lặp

| Ý định | Lựa chọn nhanh có điều kiện |
|---|---|
| Hai phía | `TopIconDuplicate` khi hai bản cùng chiều. `TopIconMirror` giữ bản gốc khi đối xứng. Nếu bản gốc đúng một phần tư đối xứng quanh gốc CPlane, xét `BuilderQuadFlip`. Tránh nhân lại chi tiết nằm trên trục. |
| Lặp quanh tâm, thẳng hàng hoặc dọc đường | `TransformArrayPolar`, `TransformArrayArrayLinear`, `TransformArrayAlongCurve`. Kiểm số phần tử có tính bản gốc, bước, tư thế và mối nối. Với vật cứng, kiểm kích thước sau biến đổi. |
| Đá dọc đường | `BuilderGemOnCrv` cho hàng đều. `BuilderGemOnCrvAdvanced` khi thuôn hoặc lệch. `BuilderGemListOnCrv` cho danh sách sẵn có. `BuilderGemOnCrvMulti` cho nhiều hàng có đường giữa chọn trước. `BuilderGemBetweenTwoCurves` khi khoảng giữa hai biên quyết định cỡ đá. |
| Đá phủ mặt | `BuilderPaveDialog` cho vùng có biên kín. `BuilderGemOnSurface` cho từng viên. Kiểm hướng pháp tuyến, gờ đá sát biên và khoảng trống ở hàng cuối. |
| Chấu, ổ, dao | `BuilderProngAdder` cho từng viên hoặc chung theo hàng. `BuilderPaveProngBuilder` cho pavé. Xem lựa chọn Mode thực tế. `BuilderGemCutter` cho dao từng viên, `BuilderChannelBuilder` cho rãnh chung. Kiểm mặt cắt, chạm gờ, chóp đá, đáy dao và kim loại còn lại trước khi nhân. |

**Đủ số viên hay phủ kín vòng?** B trang 187 mô tả đặt số viên chỉ định. Trợ giúp `BuilderGemCountOnCrv` nêu báo sức chứa nhưng bản đã thử thực sự tạo đá sau Enter. Count=12 trên đường tròn R10 chỉ trải khoảng 139°. Với 12 viên đồng cỡ, đồng hướng tương đối và cần đủ 360°, dùng một viên chuẩn ở bán kính tâm rồi `TransformArrayPolar` nếu đúng mặt phẳng. Kiểm 12 tâm cách nhau 30° và khe cuối về đầu. Xem [kết quả thử và giới hạn Mesh](runtime.md).

**Khác biệt khác.** C trang 86 mô tả Smart Pattern theo mặt, còn trợ giúp `TransformSmartPattern` nêu đường cong. Đừng thay mặt bằng đường chỉ vì tên giống. C trang 58 mô tả Emboss tạo Mesh. Không dùng khi yêu cầu loại trừ Mesh.

## Tính sơ bộ cho một hàng đá tròn

Khi tâm các viên cùng nằm trên một đường tròn phẳng và gờ đá cùng cỡ, dùng [round_layout.py](../scripts/round_layout.py) với Python 3 từ thư mục skill `lamynus-command-selection`. Tất cả chiều dài tính bằng mm. Bán kính đi qua **tâm các viên**, không mặc định bằng bán kính lòng. Khe do người dùng hoặc thiết kế quy định, không có giá trị sản xuất mặc định.

```text
python scripts/round_layout.py --radius 10 --diameter 2 --gap 0.2
python scripts/round_layout.py --radius 10 --diameter 2 --gap 0.2 --arc 120 --count 10 --stations
```

Dòng đầu cho tối đa 28 tâm trên cả vòng. Dòng sau kiểm 10 viên trên cung 120° tính **từ tâm đầu đến tâm cuối** sau khi chừa biên. Kết quả có góc và tọa độ cục bộ khi thêm `--stations`. Đặt gốc tại tâm vòng, xoay và dời đúng mặt phẳng trước khi dùng. Cung hở kiểm thêm khe giữa hai đầu qua phần còn thiếu. Không thay số viên đã chốt bằng số tối đa. Nếu không vừa, báo khe thực và ràng buộc cần đổi. Với đá nghiêng, nhiều hàng, đá khác cỡ hoặc đường tự do, đo trên hình học thật.

## Kiểm và bàn giao

- Đối chiếu số chiếc và bảng đá theo từng món, từng cỡ, rồi tính tổng. Phân biệt một chiếc với cả đôi, thân chính với mẫu dự phòng. `BuilderGemReporter` hỗ trợ kiểm kê. `BuilderMetalWeights` cần khối kín và vật liệu đúng. Kiểm từng thành phần khi có thể tích chồng nhau.
- Đo kích thước ngoài và lòng, khe hở, giao ngoài ý muốn, cạnh hở và hướng lắp. Với chi tiết rời, kiểm nhiều tư thế. Nếu chưa kiểm chuyển động liên tục, dung sai theo xưởng hoặc khả năng đúc, nêu rõ giới hạn.
- Khi bàn giao, ghi ngắn số đo đã dùng, giả định, ID hoặc lớp nguồn cần sửa, lệnh phải chạy lại, kết quả đã đo và phần chưa xác minh. Nếu người dùng chỉ cần tư vấn thì dừng ở lựa chọn và cách kiểm. Khi cần lưu qua MCP Live, dùng giao diện Lamynus theo quyền đã có.

**Đọc thêm khi cần.** [Bảng chọn lệnh và mã sách](selection.md) cho nền tảng, [chỉ mục bốn manual](manual-map.md) cho câu hỏi sâu. Quy tắc chia đá theo dây cung, kiểm lắp và ghép bộ là suy luận hình học cho Lamynus.
