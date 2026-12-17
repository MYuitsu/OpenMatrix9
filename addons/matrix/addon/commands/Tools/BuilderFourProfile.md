# Four Rail Profile

Đặt profile từ thư viện qua bốn đường rail theo vị trí/góc hoặc hai điểm bấm, tuỳ chọn quét mặt Sweep 4.

- **Mã lệnh:** `BuilderFourProfile`
- **Vị trí:** menu Tools, ô số 5
- **Icon:** `Resources/icons/tools-minimal/BuilderFourProfile.svg`
- **Gọi bằng dòng lệnh:** `BuilderFourProfile`, `FourRailProfile`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đúng 4 đường ray.
2. Chỉnh biên dạng, vị trí, Rotate Z/Y trên khung nhìn (hoặc bấm 2 điểm cắt).
3. Enter.

## Tuỳ chọn (lệnh phụ)

- Shape: 14 biên dạng trang sức.
- Position / RotateZ / RotateY: kéo trực tiếp trên khung nhìn.
- CreateSweep: tạo mặt NURBS Sweep 4 qua các tiết diện.
- DeleteCurves: xoá đường gốc.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Shape=` | Kiểu profile | comfort | flat, d, comfort, court, knife, double_knife, round, beveled, concave, cathedral, cushion, euro_shank, channel, signet |
| `Position=` | Vị trí dọc ray (%) | 50 | 2 … 98 |
| `RotateZ=` | Nghiêng Z (°) | 0 | -60 … 60 |
| `RotateY=` | Xoay Y (°) | 0 | -180 … 180 |
| `Count=` | Số mặt cắt | 1 | 1 … 5 |
| `CreateSweep=` | Tạo mặt Sweep 4 | No |  |
| `DeleteCurves=` | Xoá đường gốc | No |  |
| `ExtraPositions=` | Các điểm thêm (%) |  |  |
