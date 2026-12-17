# Smooth

Làm mượt lồng như Smooth Vertices của Blender: mỗi lần đưa điểm nửa đường về trung bình các điểm kề; giữ mép hở, crease và điểm ngoài vùng chọn.

- **Mã lệnh:** `TSClaySmooth`
- **Vị trí:** menu SubD, sau các icon có sẵn (icon đi kèm add-on, chỉ hiện khi add-on bật)
- **Icon:** `icons/TSClayMakeUniform.svg` (trong gói add-on)
- **Gọi bằng dòng lệnh:** `TSClaySmooth`, `tsSmooth`, `ClaySmoothVertices`, `SmoothVertices`
- **Cách chạy:** từng bước trên dòng lệnh; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn vật SubD (lồng), hoặc các điểm / cạnh / mặt cần làm mượt.
2. Kéo thanh Độ mượt trong Hub (hoặc gõ Strength=, mặc định 0.5) để xem trước.
3. Gõ số lần lặp hoặc Enter để áp dụng.
