# Surface Pullback

Khoét hốc bề mặt theo đường cong kín (Drop Depth, Bevel Edge, Insert Only / Cap) hoặc kéo thiết kế phẳng lên mặt.

- **Mã lệnh:** `BuilderSurfacePullback`
- **Vị trí:** menu Tools, ô số 8
- **Icon:** `Resources/icons/tools-minimal/BuilderSurfacePullback.svg`
- **Gọi bằng dòng lệnh:** `BuilderSurfacePullback`, `SurfacePullback`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn khối và đường cong kín trên/gần mặt (hoặc thiết kế phẳng rồi Enter chọn mặt).
2. Chọn Insert Only / Insert + Cap, chỉnh Drop Depth & Bevel Edge.
3. Enter để tạo.

## Tuỳ chọn (lệnh phụ)

- Mode=InsertOnly/Cap/Project.
- DropDepth: độ sâu hốc.
- BevelEdge + ExtrudeDistance: vát mép hốc.
- KeepOriginal: giữ khối gốc.

| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Chế độ Pullback | insert_only | insert_only, cap, project |
| `DropDepth=` | Độ sâu (Drop Depth) | 0.8 | 0.05 … 20 |
| `BevelEdge=` | Vát cạnh (Bevel Edge) | No |  |
| `ExtrudeDistance=` | Độ thu côn (Extrude) | 4 | 0.15 … 50 |
| `KeepOriginal=` | Giữ khối gốc | No |  |
