# Knot Builder

Nút Celtic theo lưới tương tác: bấm trái để đan chéo, bấm phải để vòng lại.

- **Mã lệnh:** `BuilderKnot`
- **Vị trí:** menu Builder, ô số 11
- **Icon:** `Resources/icons/builder-minimal/BuilderKnot.svg`
- **Gọi bằng dòng lệnh:** `BuilderKnot`, `KnotBuilder`, `Knot`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chỉnh số cột và số hàng. Bấm trái để đặt X, bấm phải để đặt L. Bấm lại cùng kiểu để bỏ ô. Dùng **Reset Grid** hoặc nhập `Grid=` để khôi phục lưới mặc định và giữ kích thước. Chuỗi `Grid=XXX/XXX` vẫn là lưới tùy chỉnh.
2. Chỉnh kích thước X, Y, dây, nắp vát và chiều cao vượt.
3. Enter hoặc bấm tâm.

## Lưu và mở mẫu

Bấm **Save** hoặc nhập `StyleSave=Mẫu 01` để lưu thông số hiện tại. Lưu trùng tên sẽ cập nhật mẫu đó. Chọn mẫu trong **Open** hoặc nhập `Style=Mẫu 01` để nạp lại. Mỗi lệnh có thư viện riêng.

Mở mẫu chỉ đổi thông số xem trước. Xác nhận để tạo hình trong một bước Undo. Esc hủy lệnh và giữ các mẫu đã lưu.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Columns=` | Số cột | 3 | 1 … 12 |
| `Rows=` | Số hàng | 2 | 1 … 12 |
| `Grid=` | Mẫu lưới (X/L/.) |  |  |
| `SizeX=` | Rộng X | 15 | 2 … 100 |
| `SizeY=` | Cao Y | 10 | 2 … 100 |
| `Width=` | Rộng dây | 1 | 0.1 … 10 |
| `Height=` | Dày dây | 0.8 | 0.1 … 10 |
| `CapHeight=` | Cao nắp vát | 0.2 | 0 … 5 |
| `CornerScale=` | Tỉ lệ góc bo | 1 | 0.1 … 1.5 |
| `CornerAngle=` | Góc bo | 45 | 10 … 80 |
| `CrossKnotHeight=` | Dày tại điểm chéo | 0.8 | 0.1 … 10 |
| `CrossCapHeight=` | Cao nắp tại chéo | 0.2 | 0 … 5 |
| `PassHeight=` | Cao vượt | 1 | 0 … 10 |
| `NurbsProfile=` | Tiết diện bo mịn | No |  |
| `CenterKnot=` | Đặt tâm tại F4 | Yes |  |
