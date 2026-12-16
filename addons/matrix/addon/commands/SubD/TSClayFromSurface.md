# SubD from Surface

Lồng TSClay lấy đúng các điểm điều khiển của mặt NURBS (mặt Plane 4 điểm ra lồng 4 điểm). Muốn nhiều điểm hơn thì dùng Rebuild.

- **Mã lệnh:** `TSClayFromSurface`
- **Vị trí:** menu TSClay, ô số 37
- **Gọi bằng dòng lệnh:** `TSClayFromSurface`, `ClayConvertSurface`, `tsConvert`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn mặt NURBS.
2. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Levels=` | Mức làm mịn khi tạo (0 = lồng) | 0 | 0 … 4 |
| `Stations=` | Số mặt dọc | 12 | 1 … 400 |
| `Points=` | Số điểm ngang | 8 | 2 … 200 |
