# Custom Rail

Tạo rail 3D (bypass…) từ ring rail và đường dáng vẽ ở Top view, kèm đường tham chiếu và chia nửa.

- **Mã lệnh:** `BuilderCustomRail`
- **Vị trí:** menu Tools, ô số 4
- **Icon:** `Resources/icons/tools-minimal/BuilderCustomRail.svg`
- **Gọi bằng dòng lệnh:** `BuilderCustomRail`, `CustomRail`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn ring rail và đường dáng vẽ ở Top view.
2. Bật/tắt đường tham chiếu, Mirror/Rotate/Split nếu cần, Enter.

## Tuỳ chọn (lệnh phụ)

- RingSizeRef / RingWidthRef: hiện đường gióng Top view.
- Mirror: đối xứng trục Y.
- Rotate: xoay 180° quanh F4.
- SplitHalves: tách nửa trên/dưới.
- DeleteCurves: xoá đường gốc.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mirror=` | Thêm rail đối xứng (Y) | No |  |
| `Rotate=` | Xoay 180° quanh F4 | No |  |
| `RingSizeRef=` | Đường gióng cỡ ni | Yes |  |
| `RingWidthRef=` | Đường gióng rộng đai | No |  |
| `RingWidth=` | Bề rộng gióng (mm) | 6 | 1 … 30 |
| `SplitHalves=` | Tách nửa trên/dưới | Yes |  |
| `DeleteCurves=` | Xoá đường gốc | No |  |
