# Launcher và cửa sổ OM9 trên Windows

## Launcher và cập nhật OM9 trên Windows

Quy tắc người dùng duyệt ngày 2026-10-12; áp dụng khi làm launcher/cập nhật OM9:

- Chỉ kiểm tra release khi người dùng mở OM9 qua launcher/icon, một lần cho mỗi lần mở. Không thêm lịch, service hay vòng lặp kiểm tra định kỳ khi đang dùng app. Mất mạng không chặn mở OM9.
- Có bản mới, người dùng nhấn **Update** thì tự tải gói chính thức, xác minh checksum/manifest và cài; không chuyển sang trang tải để yêu cầu tải/giải nén thủ công. Nhận cả version có timestamp và revision launcher, không hạ phiên bản.
- Nếu cần thay runtime/component đang được dùng, chờ người dùng lưu và đóng OM9 rồi mới cài, sau đó mở lại cùng profile; chỉ bảo trì plugin cũ mới cần đóng FreeCAD. Không tự đóng hoặc buộc tắt phiên đang làm. **Later** để lần mở sau; **Cancel** hủy tải/chờ và giữ bản đang cài.
- Lỗi tải/xác minh giữ nguyên bản đang cài; cài lỗi phải rollback cả runtime/component và launcher/cache trong AppData, giữ cấu hình/bản vẽ của người dùng.
- `installed` chỉ chứng minh cài xong và đã yêu cầu mở lại; cần báo cáo startup để xác nhận đúng executable/UI đã mở. Phân biệt code/gói đã kiểm chứng với ZIP release đã phát hành; launcher cũ có thể cần cài mới một lần để nhận luồng này.

## MCP với cửa sổ OM9

Quy tắc người dùng duyệt 2026-11-02: Codex kết nối `om9-live` để thao tác tài liệu của cửa sổ OM9 có cầu nối đang mở, dùng Controller và Undo của cửa sổ. Nếu không có cửa sổ có cầu nối hoặc có nhiều cửa sổ như vậy, báo lỗi thay vì chọn bừa; bản cũ không có cầu nối không được nhận diện. Tạo/mở bản vẽ tại giao diện OM9; `om9_save` dùng vòng đời lưu của cửa sổ. Không coi MCP headless `--mcp` là phiên tài liệu đang mở. Trên máy này biểu tượng **OpenMatrix9 MCP** và cấu hình Codex hiện dùng bản debug; kiểm tra lại sau khi đổi bản dựng. Phạm vi kiểm thử và giới hạn tại `docs/validation/2026-11-02-mcp-live-window.md`.
