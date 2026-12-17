# 3D Printing Supports

Phân tích vùng treo, tự động cắm chân đỡ (BelSupport / Matrix RP) và đặt đế in 3D.

- **Mã lệnh:** `Builder3dPrinting`
- **Vị trí:** menu Tools, ô số 20
- **Icon:** `Resources/icons/tools-minimal/Builder3dPrinting.svg`
- **Gọi bằng dòng lệnh:** `Builder3dPrinting`, `3dPrinting`, `RingSupportSprue`, `gvRPSupportSprue`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn vật cần in.
2. Chỉnh kiểu chân đỡ, góc treo, mật độ.
3. Bấm lên mẫu để thêm trụ tay (tuỳ chọn), Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SupportType=` | Kiểu chân đỡ | tapered | tapered, cylinder, tree, ring_sprue |
| `AutoSupports=` | Tự động cắm chân đỡ | Yes |  |
| `OverhangAngle=` | Góc treo tối đa | 45 | 15 … 80 |
| `DensitySpacing=` | Khoảng cách chân đỡ | 3.5 | 1 … 15 |
| `TipDiameter=` | Đường kính đầu chạm | 0.55 | 0.2 … 2 |
| `Sprues=` | Số sprue | 3 | 1 … 12 |
| `Diameter=` | Đường kính thân | 1.2 | 0.3 … 5 |
| `Length=` | Chiều cao nâng đế | 4 | 0.5 … 30 |
| `Base=` | Tạo đế | Yes |  |
| `BaseShape=` | Hình dạng đế | oval | oval, rectangle, outline |
| `BaseThickness=` | Độ dày đế | 1.2 | 0.4 … 5 |
| `MirrorX=` | Đối xứng X | No |  |
| `MirrorY=` | Đối xứng Y | No |  |
| `AutoRepair=` | Tự sửa & gộp lỗi file | No |  |
| `ManualPoints=` | Điểm trụ tay |  |  |
