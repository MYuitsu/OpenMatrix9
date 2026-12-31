# Eternity Band

Nhẫn eternity kênh: đá chạy quanh cả vòng, có kênh giữ đá và dao cắt cho từng viên.

- **Mã lệnh:** `BuilderEternity`
- **Vị trí:** menu Builder, ô số 1
- **Icon:** `Resources/icons/builder-minimal/BuilderEternity.svg`
- **Gọi bằng dòng lệnh:** `BuilderEternity`, `Eternity`, `gvEternity`, `EternityBand`, `EternityRing`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn Ring Rail hoặc cỡ nhẫn, kiểu đá, kích thước (vd. 1.5 hoặc 1.5,1.2 xen kẽ).
2. Chỉnh rộng, khoảng cách, phủ kênh, sâu kênh, chiều cao thêm, culet tới ngón hoặc kéo tay nắm trên khung nhìn.
3. Enter.

## Lưu và mở mẫu

Bấm **Save** hoặc nhập `StyleSave=Mẫu 01` để lưu thông số hiện tại. Lưu trùng tên sẽ cập nhật mẫu đó. Chọn mẫu trong **Open** hoặc nhập `Style=Mẫu 01` để nạp lại. Mỗi lệnh có thư viện riêng. Nếu đã chọn Ring Rail, đường kính theo rail. Khi chưa có rail, chọn cỡ rồi bấm Start để xem trước.

Mở mẫu chỉ đổi thông số xem trước. Xác nhận để tạo hình trong một bước Undo. Esc hủy lệnh và giữ các mẫu đã lưu.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SizeSystem=` | Hệ cỡ nhẫn | us | us, iso, diameter |
| `RingSize=` | Cỡ nhẫn | 7 | 0 … 80 |
| `EdgeProfile=` | Tiết diện mép | flat | flat, comfort, d, bevel |
| `RingWidth=` | Rộng bản | 3 | 1 … 20 |
| `CuletToFinger=` | Culet tới ngón | 0.3 | 0 … 5 |
| `GemSpacing=` | Khoảng cách đá | 0.1 | 0 … 3 |
| `ChannelWidth=` | Kênh phủ đá | 85 | 50 … 120 |
| `ChannelDepth=` | Độ sâu kênh | 0.35 | 0.1 … 5 |
| `ExtraHeight=` | Chiều cao thêm | 0.35 | 0 … 5 |
| `Cut=` | Kiểu cắt | round | round, oval, princess, cushion, emerald, asscher, baguette, marquise, pear, heart, trillion, radiant, cabochon_round, cabochon_oval |
| `Sizes=` | Cỡ đá (xen kẽ: 1.5,1.2) | 1.5 |  |
| `Material=` | Chất liệu | diamond | diamond, moissanite, cz, ruby, sapphire, emerald, amethyst, topaz, garnet, aquamarine, peridot, tanzanite |
| `DrawBand=` | Vẽ bản nhẫn | Yes |  |
