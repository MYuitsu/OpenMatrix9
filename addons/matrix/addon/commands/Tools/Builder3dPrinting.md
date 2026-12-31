# 3D Printing Supports

Phân tích vùng treo, tự động cắm chân đỡ (BelSupport / Matrix RP) và đặt đế in 3D.

- **Mã lệnh:** `Builder3dPrinting`
- **Vị trí:** menu Tools, ô số 20
- **Icon:** `Resources/icons/tools-minimal/Builder3dPrinting.svg`
- **Gọi bằng dòng lệnh:** `Builder3dPrinting`, `3dPrinting`, `RingSupportSprue`, `gvRPSupportSprue`, `gvRPSupportCylinder`, `gvRPSupportLine`, `gvRPSupport`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn vật cần in.
2. Chỉnh kiểu chân đỡ, góc treo, mật độ.
3. Bấm lên mẫu để thêm trụ tay (tuỳ chọn), Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `SupportType=` | Kiểu chân đỡ | tapered | tapered, cylinder, tree, ring_sprue, tapered_line, blend |
| `ChainSupports=` | Nối tiếp từ điểm cuối | Yes |  |
| `ArmLength=` | Chiều dài đoạn thẳng | 0.75 | 0.25 … 3 |
| `BlendTension=` | Độ căng đoạn nối | 1 | 0.1 … 3 |
| `BlendContinuity=` | Độ liên tục đoạn nối | continuity | continuity, position, tangency |
| `StartDiameter=` | Đường kính đầu chạm | 0.55 | 0.05 … 10 |
| `EndDiameter=` | Đường kính chân | 1.2 | 0.05 … 10 |
| `AutoProject=` | Chiếu điểm cuối xuống đế | Yes |  |
| `BaseZ=` | Cao độ khi chưa chọn đế (mm) | 0 | -1000 … 1000 |
| `SharedStartPoint=` | Dùng chung điểm đầu | No |  |
| `AutoSupports=` | Tự động cắm chân đỡ | Yes |  |
| `OverhangAngle=` | Góc treo tối đa | 45 | 15 … 80 |
| `DensitySpacing=` | Khoảng cách chân đỡ | 3.5 | 1 … 15 |
| `TipDiameter=` | Đường kính đầu chạm | 0.55 | 0.2 … 2 |
| `Sprues=` | Số sprue | 3 | 1 … 12 |
| `Diameter=` | Đường kính thân | 1.2 | 0.3 … 5 |
| `Length=` | Chiều cao nâng đế | 4 | 0.5 … 30 |
| `Height=` | Chiều cao trụ | 4 | -30 … 30 |
| `DefineDimensions=` | Đặt đường kính và chiều cao | No |  |
| `Base=` | Tạo đế | Yes |  |
| `BaseShape=` | Hình dạng đế | oval | oval, rectangle, outline |
| `BaseThickness=` | Độ dày đế | 1.2 | 0.4 … 5 |
| `MirrorX=` | Đối xứng X | No |  |
| `MirrorY=` | Đối xứng Y | No |  |
| `AutoRepair=` | Tự sửa & gộp lỗi file | No |  |
| `ManualPoints=` | Điểm trụ tay |  |  |
