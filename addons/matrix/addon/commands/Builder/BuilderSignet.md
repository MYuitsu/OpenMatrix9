# Signet

Nhẫn signet: mặt ấn Cross-Section / 2-Shape, tuỳ chọn Cut Bottom và tay nắm khung nhìn.

- **Mã lệnh:** `BuilderSignet`
- **Vị trí:** menu Builder, ô số 2
- **Icon:** `Resources/icons/builder-minimal/BuilderSignet.svg`
- **Gọi bằng dòng lệnh:** `BuilderSignet`, `Signet`, `gvSignet`, `SignetRing`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn Ring Rail hoặc cỡ nhẫn.
2. Chỉnh kiểu mặt, rộng/dài/dày đỉnh, dày thân, đáy hoặc kéo tay nắm.
3. Enter.

## Lưu và mở mẫu

Bấm **Save** hoặc nhập `StyleSave=Mẫu 01` để lưu thông số hiện tại. Lưu trùng tên sẽ cập nhật mẫu đó. Chọn mẫu trong **Open** hoặc nhập `Style=Mẫu 01` để nạp lại. Mỗi lệnh có thư viện riêng. Nếu đã chọn Ring Rail, đường kính theo rail. Khi chưa có rail, chọn cỡ rồi bấm Start để xem trước.

Mở mẫu chỉ đổi thông số xem trước. Xác nhận để tạo hình trong một bước Undo. Esc hủy lệnh và giữ các mẫu đã lưu.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SizeSystem=` | Hệ cỡ nhẫn | us | us, iso, diameter |
| `RingSize=` | Cỡ nhẫn | 7 | 0 … 80 |
| `SignetType=` | Chế độ Signet | cross_section | cross_section, two_shape |
| `TopProfile=` | Hình mặt đỉnh | oval | oval, round, cushion, square, octagonal, shield |
| `EdgeProfile=` | Tiết diện thân | comfort | comfort, flat, d, knife |
| `MiddleProfile=` | Tiết diện giữa | d | d, comfort, flat, knife |
| `TopLength=` | Dài mặt đỉnh | 14 | 2 … 35 |
| `TopWidth=` | Rộng đỉnh | 12 | 1 … 30 |
| `TopThickness=` | Dày đỉnh | 4 | 0.5 … 20 |
| `ShankThickness=` | Dày vai 3/9h | 2.2 | 0.5 … 12 |
| `MiddleWidth=` | Rộng vai giữa (2 Shape) | 6 | 1 … 25 |
| `BottomWidth=` | Rộng đáy | 3 | 1 … 20 |
| `BottomThickness=` | Dày đáy | 1.6 | 0.5 … 10 |
| `CutBottom=` | Cắt bo đáy (Cut Bottom) | Yes |  |
| `BottomWidthScale=` | Tỉ lệ rộng đáy | 100 | 40 … 200 |
| `BottomLengthScale=` | Tỉ lệ dài đáy | 100 | 40 … 200 |
| `BottomCutAngle=` | Góc cắt đáy | 45 | 10 … 85 |
