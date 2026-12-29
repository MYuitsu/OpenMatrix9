# Projects catalog: phục hồi sau lỗi RAM lúc khởi động

Phạm vi: catalog mặc định tại `%APPDATA%/OpenMatrix9/project-catalog.json`, host Rust trong checkout L:\OpenMatrix9. Run: `build/standalone-validation/ui-artifacts/tools-project-ram-20261227`.

Catalog hiện tại dài 874 byte, một project, không có snapshot Job Bag. Bản dựng trước sửa cũng mở được khi RAM đã đủ; vì vậy chưa có bằng chứng catalog hỏng hoặc gây rò RAM. Lỗi xác định trong code là từ chối admission lúc khởi động bị giữ vĩnh viễn: catalog không tự tải lại khi hệ thống có RAM trở lại, và MCP live cũng không tự khởi động lại.

## Thay đổi

- Chỉ các lỗi thiếu physical RAM, system commit hoặc external headroom tạm thời mới được chờ và thử lại sau 5 giây. Không nới hạn mức hoặc bỏ qua admission. Lỗi định dạng, integrity, I/O và dữ liệu stale tiếp tục báo lỗi.
- Chỉ tự thử lại nếu đường dẫn, generation và revision project vẫn khớp lần tải ban đầu. Chờ khi Info còn bản nháp hoặc confirmation đang mở; không thay project đã có chỉnh sửa mới.
- Manager có Retry loading catalog qua confirmation Refresh hiện hữu. Tải thành công xóa trạng thái lỗi và báo catalog đã mở; không ghi đè catalog nguồn.
- MCP live thử khởi động lại riêng khi chính lỗi admission tạm thời làm nó thất bại. Auth, loopback và vòng đời cầu nối giữ nguyên.

## Bằng chứng

Ba ca `project_catalog_memory` đạt tại `build/logs/cargo-20261227-201326-672631-39976.log`: admission bị từ chối rồi hồi phục; không ghi đè edit mới; chờ bản nháp và vẫn từ chối catalog hỏng. Các ca dùng mẫu RAM kiểm thử xác định, không gây áp lực lên RAM Windows thật. Không chạy suite rộng.

Host sau sửa build đạt tại `build/logs/cargo-20261227-201539-823798-50064.log`. Đã mở cửa sổ thật bằng catalog mặc định, không đặt `OM9_PROJECT_CATALOG` hoặc `OM9_MAX_BYTES`. GUI và MCP live hoạt động; `default-memory-after-fix.json` trong run ghi 36.481 byte được coordinator theo dõi và physical headroom 11.954.903.989 byte tại thời điểm đo. Đây không phải tổng RAM tiến trình, native peak hoặc bằng chứng không rò RAM.

Catalog có SHA-256 `93b669e15026b8c347bb0aa346a9a296be23bd9f437fe28ab3c5d19e7d4a6064` trước và sau. Bản sao trước kiểm thử ở `default-catalog-before.json` trong run riêng. Không đổi pagefile, tắt guard hoặc đóng ứng dụng khác của người dùng. Mẫu máy 64 GiB vẫn giữ dự phòng vật lý khoảng 6,4 GiB và giới hạn managed 60% như trước.

Chưa tạo OOM thật trên Windows hoặc xác nhận mọi catalog lớn. Lỗi từ chối tạm thời ban đầu không tái hiện trên OS khi headroom hiện đã đủ; phục hồi low→high được chứng minh bằng ca admission xác định, còn lần mở catalog thật chứng minh đường dẫn mặc định hoạt động. Các gate nghiệm thu Project Manager khác giữ nguyên.
