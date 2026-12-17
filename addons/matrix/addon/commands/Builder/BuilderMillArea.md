# Mill Area

Đường bao đồ gá theo kích thước nhập hoặc dao cắt vùng kín.

- **Mã lệnh:** `BuilderMillArea`
- **Vị trí:** menu Builder, ô số 15
- **Icon:** `Resources/icons/builder-minimal/BuilderMillArea.svg`
- **Gọi bằng dòng lệnh:** `BuilderMillArea`, `MillArea`, `MillLargeFixtureArea`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn Fixture Outline và nhập kích thước đồ gá, hoặc chọn đường cong kín cho chế độ dao cắt.
2. Kiểm tra bản xem trước rồi Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ | cutter | cutter, fixture_cam, fixture_outline |
| `FixtureX=` | Rộng đồ gá X | 40 | 0.1 … 1000 |
| `FixtureY=` | Dài đồ gá Y | 30 | 0.1 … 1000 |
| `Spacing=` | Khoảng cách rãnh | 0.4 | 0.05 … 5 |
| `Width=` | Rộng rãnh | 0.3 | 0.02 … 5 |
| `ToolDiameter=` | Đường kính dao | 1.5 | 0.1 … 12 |
| `Stepover=` | Bước dịch ngang | 50 | 5 … 100 |
| `Stepdown=` | Bước cắt Z | 0.3 | 0.02 … 2 |
| `SafeZ=` | Z an toàn | 5 | 0.2 … 30 |
| `FixtureMargin=` | Lề vùng gá (mm) | 2 | 0 … 20 |
| `Depth=` | Sâu | 0.15 | 0.01 … 5 |
| `Angle=` | Góc | 45 | -90 … 90 |
| `Cross=` | Đan chéo | Yes |  |
