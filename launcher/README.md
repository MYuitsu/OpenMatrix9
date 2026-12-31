# Khởi động Lamynus trên Windows

Lamynus chạy độc lập. Trong gói phát triển Windows x64, giải nén toàn bộ tệp rồi mở `Start-Lamynus.cmd` hoặc `lamynus.exe` trong thư mục `Lamynus`. Dự án dùng định dạng `.lamx`. Xem [các bản đã phát hành](https://github.com/MYuitsu/Lamynus/releases) để chọn hướng dẫn khớp với gói của bạn.

## Hướng dẫn cho bản tích hợp FreeCAD trước đây

Các tập lệnh trong thư mục này dành cho những phiên bản chạy bên trong FreeCAD. Phần dưới chỉ áp dụng cho gói tích hợp đó.

1. Cài [FreeCAD 1.1.4 Windows x64 chính thức](https://github.com/FreeCAD/FreeCAD/releases/tag/1.1.4), mặc định tại `C:\Program Files\FreeCAD 1.1`.
2. Giải nén **toàn bộ** gói launcher vào một thư mục.
3. Mở tệp `.cmd` trong gói. Tập lệnh cài đặt hoặc cập nhật plugin trong thư mục Mod của FreeCAD, tạo lối tắt trên Desktop và trong Start Menu rồi mở bàn làm việc.
4. Các lần sau, dùng lối tắt đã tạo. Trình khởi động lưu trong AppData nên có thể di chuyển thư mục giải nén.

Khi có bản cập nhật của gói tích hợp, có thể dùng nút **Update** hoặc giải nén gói mới và mở lại tệp `.cmd` đi kèm. Bản cũ được giữ trong thư mục sao lưu của trình khởi động, bên ngoài thư mục Mod. Khi gói không đổi, script bỏ qua bước chép lại.

Launcher **chỉ kiểm tra GitHub khi bạn mở plugin** bằng lối tắt hoặc tệp `.cmd`, một lần cho lần mở đó. Không có lịch hay vòng lặp kiểm tra khi đang làm việc. Nếu có bản mới, nhấn **Update**: launcher tự tải gói SetupLauncher và `SHA256SUMS.txt` đúng release, xác minh checksum cùng toàn bộ file trong manifest, rồi tự cài. Không cần mở trang tải, tải ZIP hay giải nén bằng tay. Nếu FreeCAD đang mở, cửa sổ cập nhật chờ bạn **lưu và đóng**; sau đó tự cài và mở lại plugin với cùng host/profile. Nó không tự đóng hoặc buộc tắt ứng dụng. Có thể nhấn **Cancel** lúc tải/chờ đóng; bản đang cài vẫn được giữ.

Chọn **Later** để tiếp tục làm việc; lần mở sau vẫn có thể cập nhật. Mất mạng/GitHub giới hạn truy cập vẫn mở plugin bình thường. Gói hỏng bị từ chối, cài lỗi thì khôi phục plugin và launcher trước đó. Bản thử nghiệm được ghi rõ; nhận cả revision launcher mới, không hạ phiên bản. Không dùng nút Update để cập nhật FreeCAD; bản launcher này vẫn yêu cầu FreeCAD **1.1.4**.

Không cần Administrator, source FreeCAD hay Rust. Bản này dành cho FreeCAD **1.1.4**; nếu cài FreeCAD ở đường dẫn khác, chạy PowerShell với `-FreeCADPath "D:\FreeCAD 1.1\bin\FreeCAD.exe"`. Có thể dùng `-SkipUpdateCheck` khi cần bỏ kiểm tra mạng cho một lần mở.

Log nằm ở tệp `launcher.log` trong thư mục trình khởi động tại `%APPDATA%\FreeCAD\v1-1`; mỗi lần mở có thêm file `start-*.json`. Kết quả kiểm tra/cập nhật nằm trong `update-check.json`; gói tải và staging nằm dưới thư mục con `updates`. Khi cài xong, trạng thái `installed` xác nhận cài thành công và đã yêu cầu mở lại; xem `start-*.json` mới để kiểm tra workbench khởi động. Cấu hình và bản vẽ nằm ngoài thư mục plugin không bị thay thế. Biểu tượng dùng hình ảnh do chủ dự án cung cấp.

Phiên bản dạng `aa.bb.cc-yyyyMMddhhmm` được so sánh theo ba số, rồi thời gian build. Gói cũ dạng `aa.bb.cc` vẫn được nhận; revision launcher chỉ phân biệt các gói có cùng phiên bản ứng dụng. Xem phiên bản đầy đủ trên tag release và tên ZIP trước khi cài.

Đây là bản thử nghiệm. Hãy hoàn tất/hủy lệnh đang vẽ trước khi chuyển tài liệu. Xem hướng dẫn và giới hạn đầy đủ trong tệp `INSTALL.vi.md` đi kèm.
