# TSClay Hub

Bảng TSClay: mọi công cụ TSClay (Clayoo + T-Splines) trong một lệnh. Chọn công cụ trong bảng BUILDERS (hoặc gõ Tool=…), lệnh chạy công cụ đó ngay; chuột phải để chạy lại công cụ vừa dùng.

- **Mã lệnh:** `TSClayHub`
- **Vị trí:** menu SubD, sau các icon có sẵn (icon đi kèm add-on, chỉ hiện khi add-on bật)
- **Icon:** `icons/TSClayHub.svg` (trong gói add-on)
- **Gọi bằng dòng lệnh:** `TSClayHub`, `tsHub`, `TSClay`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Gọi TSClayHub.
2. Chọn công cụ trong bảng BUILDERS (Tool).
3. Làm theo câu nhắc của công cụ.
4. Chuột phải để lặp lại.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Tool=` | Công cụ | sphere | box, sphere, cylinder, cone, torus, plane, pipe, loft, revolve, from_curve, from_surface, from_mesh, select_loop, select_ring, paint, select_all, select_none, grow, shrink, invert, edit_item, extrude, extrude_curve, inset, offset, divide, knife, insert_point, slide, bridge, append, fill, merge, weld, unweld, collapse, flatten, make_uniform, symmetry, thicken, crease, remove_creases, weight, level, smooth, to_nurbs |
| `Levels=` | Mức làm mịn khi tạo (0 = lồng) | 0 | 0 … 4 |
| `Sides=` | Số cạnh vòng | 8 | 3 … 64 |
| `SizeX=` | Size X | 10 | 0.1 … 1000 |
| `SizeY=` | Size Y | 10 | 0.1 … 1000 |
| `SizeZ=` | Size Z | 10 | 0.1 … 1000 |
| `SegmentsX=` | Segments X | 2 | 1 … 32 |
| `SegmentsY=` | Segments Y | 2 | 1 … 32 |
| `SegmentsZ=` | Segments Z | 2 | 1 … 32 |
| `SizeX=` | Size X | 10 | 0.1 … 1000 |
| `SizeY=` | Size Y | 10 | 0.1 … 1000 |
| `SegmentsX=` | Segments X | 2 | 1 … 64 |
| `SegmentsY=` | Segments Y | 2 | 1 … 64 |
| `Mode=` | Sphere Mode | quad | quad, polygonal |
| `Radius=` | Radius | 5 | 0.05 … 500 |
| `Sides=` | Sides | 8 | 4 … 64 |
| `SegmentsZ=` | Segments Z | 4 | 2 … 64 |
| `Radius=` | Radius | 3 | 0.05 … 500 |
| `Height=` | Height | 6 | 0.05 … 1000 |
| `Sides=` | Sides | 8 | 3 … 64 |
| `Segments=` | Segments Z | 2 | 1 … 64 |
| `TopCap=` | Top Cap | polygonal | polygonal, ngon, none |
| `BottomCap=` | Bottom Cap | polygonal | polygonal, ngon, none |
| `Radius=` | Radius | 3 | 0.05 … 500 |
| `TopRadius=` | Top Radius | 0 | 0 … 500 |
| `Height=` | Height | 6 | 0.05 … 1000 |
| `Sides=` | Sides | 8 | 3 … 64 |
| `Segments=` | Segments | 2 | 1 … 64 |
| `BottomCap=` | Bottom Cap | polygonal | polygonal, ngon, none |
| `TopCap=` | Top Cap | polygonal | polygonal, ngon, none |
| `Radius=` | Radius | 8 | 0.05 … 500 |
| `TubeRadius=` | Tube Radius | 1.5 | 0.05 … 200 |
| `Sides=` | Sides | 16 | 3 … 128 |
| `Segments=` | Segments | 8 | 3 … 64 |
