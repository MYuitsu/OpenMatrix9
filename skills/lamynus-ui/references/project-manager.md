# Project Manager nhúng và workspace (người dùng duyệt 2026-11-17)

Khi workspace catalog và Project Manager nhúng cùng tồn tại, giữ nguyên dữ liệu nhúng khi lưu; chỉ nhập vào workspace qua thao tác rõ ràng, cấp lại ID cục bộ, giữ bag legacy inline và từ chối nhập nguyên lô nếu hủy, dữ liệu lỗi hoặc nguồn thay đổi. Đây là quy tắc Lamynus do người dùng duyệt, không phải kết luận về định dạng Matrix gốc. Bằng chứng và giới hạn kiểm thử: `docs/validation/2026-11-17-project-manager-p07.md`; nghiệm thu desktop còn mở.

Khi Info của project có bản nháp đang mở, không đổi project qua sidebar và không bắt đầu import/refresh catalog; từ chối áp dụng kết quả import hoặc tải catalog đến trong thời gian đó. Bản nháp kết thúc khi Save, Cancel hoặc đóng cửa sổ. Nếu New/Open thay manager trong trường hợp không có workspace catalog, giữ bản nháp cũ để người dùng sao chép nhưng vô hiệu hóa Save và các thao tác phụ thuộc project; không gắn lại vào ID trùng của catalog mới. Người dùng duyệt quy tắc bảo vệ bản nháp ngày 2026-11-17; desktop và các thời điểm chuyển trạng thái thực vẫn cần nghiệm thu.

Khi đổi thư mục project, nếu catalog nguồn đã bị phiên khác sửa trên đĩa, từ chối chuyển bản cũ; sau khi tải lại catalog mới, người dùng có thể thử lại. Quy tắc Lamynus được người dùng duyệt ngày 2026-11-17; kiểm thử Windows và giới hạn cạnh tranh hệ thống tệp được ghi tại `docs/validation/2026-11-17-project-manager-p07.md`.

Trên Windows, khi đổi thư mục project, có thể dùng lại catalog đích đã tồn tại nếu manifest và toàn bộ asset cần thiết khớp chính xác catalog đang chuyển, không ghi đè; từ chối nếu nội dung khác hoặc thiếu asset. Người dùng duyệt ngày 2026-11-17; bằng chứng thử lại sau tiến trình kết thúc và giới hạn tại `docs/validation/2026-11-17-project-manager-p07.md`.

Khi lọc Job Bag, giữ nguyên block lồng nếu các phần tử bên trong cùng một loại đã xác định; từ chối lọc block hỗn hợp hoặc chưa xác định để tránh lấy thiếu hoặc lấy dư. Khi Load, có thể xác định lại loại của block từ archive đã kiểm tra, kể cả khi metadata cũ ghi chưa xác định. Người dùng duyệt ngày 2026-11-17; bằng chứng và giới hạn tại `docs/validation/2026-11-17-project-manager-p07.md`.
