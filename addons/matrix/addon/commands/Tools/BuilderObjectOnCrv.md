# Object on Curve

Rải bản sao vật (dựng ở gốc CPlane) dọc đường cong, co dần, xoay dần.

- **Mã lệnh:** `BuilderObjectOnCrv`
- **Vị trí:** menu Tools, ô số 25
- **Icon:** `Resources/icons/tools-minimal/BuilderObjectOnCrv.svg`
- **Gọi bằng dòng lệnh:** `BuilderObjectOnCrv`, `ObjectOnCrv`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đường cong và vật.
2. Chỉnh số lượng / khoảng cách.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Theo | count | count, spacing |
| `Count=` | Số bản sao | 10 | 1 … 1000 |
| `Spacing=` | Khoảng cách | 2 | 0.05 … 100 |
| `EndScale=` | Tỉ lệ cuối | 100 | 1 … 500 |
| `Rotation=` | Xoay dần tới | 0 | -720 … 720 |
| `StartPosition=` | Vị trí đầu | 0 | 0 … 99.9 |
| `EndPosition=` | Vị trí cuối | 100 | 0.1 … 100 |
| `Roll=` | Góc quay | 0 | -360 … 360 |
| `ZOffset=` | Dịch theo pháp tuyến | 0 | -100 … 100 |
| `StartScale=` | Tỷ lệ đầu | 100 | 1 … 500 |
| `Mirror=` | Đối xứng tỷ lệ và góc tại giữa | No |  |
| `Flip=` | Lật hướng | No |  |
