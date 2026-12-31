# Chuyển mã nguồn và bộ nhận diện sang Lamynus

**Cập nhật ngày 31/12/2026** · [Kho mã nguồn](https://github.com/MYuitsu/Lamynus) · [Bằng chứng chuyển kho](validation/2026-12-31-lamynus-repository.md)

**Đã triển khai trên Windows ngày 31/12/2026.** Bản phát triển sử dụng tệp dự án `.lamx` và bộ biểu tượng Lamynus Gold. Xem [kiểm thử mã nguồn](validation/2026-12-31-lamynus-identifiers.md) và [rà soát quyền](validation/2026-12-31-lamynus-lamx.md).

## 1. Kho GitHub và đường dẫn cập nhật

| Hạng mục | Trạng thái | Cách kiểm tra |
| --- | --- | --- |
| Đổi tên tại chỗ, giữ người sở hữu và chế độ công khai | Đã xong | ID kho `1406895673`. Đã đối chiếu 12 nhánh, 21 thẻ, 14 bản phát hành và 62 tệp đính kèm trước và sau khi đổi tên. |
| Trang giới thiệu và tải về | Đã xong | [Commit 11ec101a](https://github.com/MYuitsu/Lamynus/commit/11ec101a64cdcd31954f1c0476ea6ec465a4aa6a) trên `main` chỉ sửa ba README. Đã gỡ hình số 9 khỏi phần đầu trang và giữ tên tệp cũ trong hướng dẫn mở gói. |
| Bản làm việc hiện tại | Đã xong | `origin` dùng `https://github.com/MYuitsu/Lamynus.git` cho cả tải và đẩy. Giữ nguyên thư mục làm việc để tránh làm hỏng đường dẫn công cụ, worktree và cấu hình cục bộ. |
| Tài liệu, CI và trình khởi động FreeCAD | Đã đổi tên | Các bản trình khởi động đã cài vẫn thuộc phiên bản phát hành tương ứng. |

[Commit d96a23b5](https://github.com/MYuitsu/Lamynus/commit/d96a23b52f8530a868f648b41203c7c7a3ba445b) đã gỡ 790 thư mục tham khảo khỏi cây hiện tại trên `main` và thêm quy tắc bỏ qua. Bản sao riêng trên máy đã được đối chiếu đủ 7.901 tệp. Các phiên bản cũ vẫn có thể truy cập qua lịch sử Git.

Với các bản clone khác, kiểm tra `git remote -v` trước. Nếu `origin` trỏ tới kho cũ và dùng HTTPS, chạy `git remote set-url origin https://github.com/MYuitsu/Lamynus.git`. Nếu dùng SSH, giữ giao thức bằng URL `git@github.com:MYuitsu/Lamynus.git`. Xác nhận bằng `git ls-remote origin HEAD`.

Giữ trống tên kho cũ để duy trì chuyển hướng. Kiểm tra các hệ thống ngoài kho có dùng tên cũ làm điều kiện nhận webhook, gọi GitHub Action hoặc xác minh nguồn gói. [GitHub mô tả các giới hạn của chuyển hướng](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository).

## 2. Rà soát quyền trước khi phát hành

Tên mới giúp phân biệt sản phẩm. Quyền với mã, hình ảnh và tài liệu vẫn cần được kiểm tra riêng theo [hướng dẫn về quyền tác giả của WIPO](https://www.wipo.int/en/web/copyright/faq-copyright). Hồ sơ [G00-06](../implementation/evidence/M00/G00-06/GATE-CLOSEOUT.md) ghi nhận quyết định của dự án ở thời điểm trước. Chưa có kết luận về nhãn hiệu Lamynus.

| Ưu tiên | Việc cần làm | Bằng chứng cần lưu |
| --- | --- | --- |
| 1. Tên và biểu trưng | Tra Lamynus cùng các tên phát âm hoặc viết gần giống cho phần mềm CAD và dịch vụ dự kiến ở Việt Nam cùng từng thị trường phân phối. Dùng [hướng dẫn của Cục Sở hữu trí tuệ](https://ipvietnam.gov.vn/hot-news-tisc_ip-hub/-/asset_publisher/OVX2E6EdHTmH/content/huong-dan-su-dung-thu-vien-so-ve-so-huu-cong-nghiep-tren-nen-tang-wipo-publish-e-tra-cuu-nhan-hieu-nop-on-tai-viet-nam) và [WIPO](https://www.wipo.int/en/web/global-brand-database). | Ghi ngày, lãnh thổ, hàng hóa, chủ đơn, trạng thái và số đơn gần nhất. Một [danh sách của PenCom, trang 7](https://www.pencom.gov.ng/wp-content/uploads/2023/01/18-DECEMBER-2023.pdf#page=7) có tên **Lamynus Nigeria Limited**. Cần phân biệt tên doanh nghiệp này với quyền nhãn hiệu phần mềm. Nhờ chuyên gia đánh giá trường hợp gần giống. |
| 2. Mã tham khảo | Đối chiếu [startup.rs](../crates/lamynus-app/src/startup.rs) và [window_identity_guard.rs](../crates/lamynus-app/src/window_identity_guard.rs) với [hồ sơ M01](../implementation/design/M01/LAMYNUS-L3-01-01-001/source_crosswalk.json). Hồ sơ ghi không sao chép, chú thích trong mã dùng từ “Adapted”. Tệp thứ hai chỉ dùng cho kiểm thử. | Xác minh phần tự viết, phần chuyển thể và quyền sử dụng theo đúng phiên bản nguồn. Ghi lại căn cứ theo tệp. Nếu chưa đủ căn cứ, tách phần liên quan để xem xét, xin phép hoặc viết lại độc lập. |
| 3. Tài sản và giao diện | Kiểm lại nguồn của biểu trưng, ảnh khởi động, SVG, phông, thư viện đá, mẫu 3D và ảnh hướng dẫn. Dùng nhận diện và câu chữ riêng cho Lamynus. Tách tên dùng để tương thích khỏi thương hiệu quảng bá. | Ghi tác giả, bằng chứng cho phép phân phối và vị trí trong gói. Loại tài sản chưa rõ quyền khỏi gói dự kiến. Giữ dữ liệu tham khảo riêng theo [chính sách dự án](private-reference-policy.md). |
| 4. Giấy phép gói thực tế | Đối chiếu `Cargo.lock`, từng DLL và thư viện đóng gói với [LICENSE](../LICENSE), [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md), các giấy phép trong `Resources/licenses/` và phần OCCT đã sửa. | Lưu danh mục thành phần và bản quyền cho từng hệ điều hành, mã nguồn hoặc cách nhận mã nguồn theo điều kiện tương ứng. Giữ ghi công, giấy phép và lịch sử xuất xứ. |

## 3. Phạm vi đã triển khai

- **Ứng dụng** dùng Lamynus cho cửa sổ, khởi động, hộp thoại, thông báo, tên gói và chương trình thực thi. Icon Lamynus Gold dùng cho ứng dụng. Các biểu tượng lệnh giữ hình và chức năng riêng.
- **Tệp dự án** dùng `.lamx` và chữ ký LAMX. Mở tệp cũ, kể cả sau khi đổi phần mở rộng, phải báo lỗi và giữ nguyên tài liệu hiện hành. Tệp mẫu dùng `.lamstyle` và danh mục dự án dùng `.lamproject`. Không chuyển đổi tệp của người dùng.
- **Mã nguồn và công cụ** dùng `lamynus-` cho crate, `lamynus_` cho hàm SDK và MCP, `LAMYNUS_` cho biến môi trường, `.lamynus/settings/` cho thiết lập cục bộ và `.lamplugin` cho gói plugin. 19 [skill Lamynus](lamynus-skills.md) dùng đường dẫn mới. Mã lệnh và mã yêu cầu dùng tiền tố `LAMYNUS-`. Script gọi theo ID cần lấy mã mới từ danh mục.
- **Đóng gói** đã cập nhật quy trình Windows, macOS và Linux. Kiểm tra riêng từng nền tảng trước khi phát hành. Giữ gói đã phát hành theo tên và định dạng gốc.

## 4. Trước khi phát hành gói cài đặt

1. Chủ dự án xác nhận quyền phân phối bộ Gold. Tiếp tục rà soát nhãn hiệu, các tệp tham khảo và nguồn gốc mã còn thiếu căn cứ. Đối chiếu [309 phụ thuộc Rust](validation/2026-12-31-lamynus-dependencies.csv) với thư viện thực sự được đưa vào từng gói.
2. Kiểm tra `python tools/public_source_audit.py --publication`, giấy phép, nguồn tương ứng và bản đóng gói cho từng hệ điều hành.
3. Chỉ công bố mã, tài sản và bản phát hành theo chỉ dẫn của chủ kho. Nếu cần trở lại phần mềm cũ, mở bản sao dữ liệu gốc bằng đúng phiên bản. Không đổi tên tệp để chuyển định dạng.
