# Profile Placer

Đặt các profile đa dụng (14 biên dạng) lên ring rail hoặc đường cong; kéo tay nắm trực tiếp trên khung nhìn.

- **Mã lệnh:** `BuilderProfilePlacer`
- **Vị trí:** menu Tools, ô số 2
- **Icon:** `Resources/icons/tools-minimal/BuilderProfilePlacer.svg`
- **Gọi bằng dòng lệnh:** `BuilderProfilePlacer`, `ProfilePlacer`, `gvProfilePlacer`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn ring rail (hoặc thêm rail ngoài thứ 2).
2. Chọn kiểu đặt (Theo bộ ni / Đặt tự do) và hình biên dạng.
3. Kéo tay nắm trên khung nhìn hoặc chỉnh thông số, Enter.

## Tuỳ chọn (lệnh phụ)

- Mode=RingSet/FreePlace.
- Shape=Flat/D/Comfort/Court/Knife/DoubleKnife/Round/Beveled/Concave/Cathedral/Cushion/EuroShank/Channel/Signet.
- Orientation=YAxis/Origin/Flat.
- Mirror: thêm profile đối xứng.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ đặt | ring_set | ring_set, free_place |
| `SizeSystem=` | Hệ cỡ nhẫn | us | us, iso, vnm, diameter |
| `RingSize=` | Cỡ nhẫn | 7 | 0 … 80 |
| `Shape=` | Kiểu profile | comfort | flat, d, comfort, court, knife, double_knife, round, beveled, concave, cathedral, cushion, euro_shank, channel, signet |
| `Count=` | Số profile (3 hoặc 5) | 3 | 3 … 5 |
| `Position=` | Vị trí trên ray (°) | 0 | 0 … 360 |
| `TopWidth=` | Rộng đỉnh | 4 | 0.5 … 30 |
| `TopHeight=` | Cao đỉnh | 2 | 0.2 … 20 |
| `SideWidth=` | Rộng bên | 3 | 0.5 … 30 |
| `SideHeight=` | Cao bên | 1.8 | 0.2 … 20 |
| `BottomWidth=` | Rộng đáy | 2.5 | 0.5 … 30 |
| `BottomHeight=` | Cao đáy | 1.5 | 0.2 … 20 |
| `Tilt=` | Nghiêng Tilt (°) | 0 | -85 … 85 |
| `Twist=` | Xoắn Twist (°) | 0 | -85 … 85 |
| `Roll=` | Lăn Roll (°) | 0 | -85 … 85 |
| `XOffset=` | Dịch X (mm) | 0 | -10 … 10 |
| `YOffset=` | Dịch Y / Cao (mm) | 0 | -10 … 10 |
| `Orientation=` | Hướng mặt cắt | y_axis | y_axis, origin, flat |
| `Mirror=` | Đối xứng profile | No |  |
| `MirrorRotate=` | Đảo góc và dịch X khi đối xứng | Yes |  |
| `AddedStations=` | Các điểm đã đặt |  |  |
| `ZOffset=` | Dịch theo tiếp tuyến (mm) | 0 | -10 … 10 |
