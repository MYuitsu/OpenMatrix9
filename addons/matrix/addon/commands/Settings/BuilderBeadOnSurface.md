# Bead on Surface

Bấm lên mặt để đặt bi (hoặc vật thể dựng ở gốc F4).

- **Mã lệnh:** `BuilderBeadOnSurface`
- **Vị trí:** menu Settings, ô số 9
- **Icon:** `Resources/icons/settings-minimal/BuilderBeadOnSurface.svg`
- **Gọi bằng dòng lệnh:** `BuilderBeadOnSurface`, `BeadOnSurface`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn mặt (và vật thể khi Mode=Object).
2. Khi cần cho vật thể đi theo đường dẫn, bật **Curve** rồi chọn đường nằm trên mặt.
3. Rê chuột để xem hướng của bản sao và bấm các điểm đặt.
4. Enter.

## Tuỳ chọn (lệnh phụ)

- Mode: Bead / Object.
- Copy: đặt liên tục.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Scale=` | Đường kính bi | 0.8 | 0.1 … 10 |
| `VerticalOffset=` | Lệch theo pháp tuyến | 0 | -5 … 5 |
| `Mode=` | Kiểu | bead | bead, object |
| `Curve=` | Đặt theo đường trên mặt và xoay theo tiếp tuyến | No |  |
| `Copy=` | Đặt liên tục | Yes |  |
| `ObjectAngle=` | Góc xoay vật thể | 0 | -180 … 180 |
| `Flip=` | Đảo hướng vật thể | No |  |
