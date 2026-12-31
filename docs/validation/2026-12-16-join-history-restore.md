# Join History khi mở lại tệp LAMYNUS

Phạm vi LAMYNUS-L3-03-13-005 trên Windows, Rust và Controller hiện hành. Mẫu kiểm thử công khai dùng hai đoạn thẳng, trong đó một đoạn có phép tịnh tiến.

## Đường đọc tệp

Kiểm tra cũ dùng Archive::open rồi tạo Controller từ document. Cách này bỏ qua bước phân giải bộ tính lại History. Khi dùng Controller::open_archive_for_batch như MCP, JoinHistory phiên bản 1 bị đánh dấu Unresolved dù đã có JoinHistoryProducer. Đã đăng ký đúng bộ tính của lamynus-app trong supported_replay_modules.

## Tính lại không đổi hình

Tính lại đường con khi chưa sửa cha có thể tăng phiên bản kết quả mà giữ nguyên tọa độ. Lúc đó giao dịch trước đây bỏ qua cập nhật đối tượng và bị từ chối vì khác phiên bản. Giao dịch mới giữ cả thay đổi phiên bản hình học. Quy tắc kiểm tra tính nhất quán của PublishedResult giữ nguyên.

## Kiểm chứng

| Lượt kiểm tra | Kết quả | Nhật ký trong build/logs |
| --- | --- | --- |
| Mở lại qua Controller trước sửa | Unresolved | cargo-20261216-144404-828106-36812.log |
| Tính lại cùng hình sau khi nhận đúng bộ tính | Stale | cargo-20261216-144837-529283-13648.log |
| Join History, giao diện và Outside Ring Rail | 6 + 45 + 4 đạt | cargo-20261216-144905-005594-58640.log |
| History Updates | 8 đạt | cargo-20261216-145125-947791-17600.log |
| LAMYNUS debug với hai worker BRep hiện có | Đạt | cargo-20261216-145147-398038-15732.log |

Ca host_join_history_keeps_parents_records_recipe_and_undoes_together kiểm tra đầu ra trước và sau khi mở lại, trạng thái Clean khi tính lại, hai ID cha, Undo và Redo. Sau khi kéo điểm cuối của cha, điểm cuối con chuyển từ x = 2 sang x = 3 mm. Một ca riêng trên vòm NURBS của bản dựng riêng cũng tính lại được và giữ nguyên hình. Các bài UI chạy theo bộ kiểm thử tự động. Chưa đo thời gian xem trước hoặc thao tác chuột trực tiếp khi mở lại tệp. Tệp đã được lưu lại với trạng thái Unresolved từ bản chương trình cũ chưa được kiểm chứng phục hồi.
