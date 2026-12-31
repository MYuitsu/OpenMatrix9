# Object on Curve

Rải bản sao của vật hoặc đá dọc đường cong, giữ vật và đường nguồn.

- **Mã lệnh:** `BuilderObjectOnCrv`
- **Vị trí:** menu Tools, ô số 25
- **Icon:** `Resources/icons/tools-minimal/BuilderObjectOnCrv.svg`
- **Gọi bằng dòng lệnh:** `BuilderObjectOnCrv`, `ObjectOnCrv`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn đường và vật. Với đường đã chọn, dùng F6 rồi Object on Curve Sel và chọn vật.
2. CPlane dùng gốc mặt phẳng dựng. F4 và Down dùng vật dựng tại gốc thế giới, trục âm Z hướng về tâm hoặc thẳng xuống. Với Direction=Object, chọn thêm điểm, đường hoặc mặt NURBS làm đích cuối cùng. Flip đảo hướng.
3. Kéo tay nắm hồng để chỉnh đoạn, đỏ để dịch theo pháp tuyến, trắng để xoay, xanh lam để chỉnh tỉ lệ đầu và cuối. Kéo tay nắm tím để chỉnh bước.
4. Spacing chia đều với bước tối thiểu. Fixed giữ đúng bước. Gem Size dùng bề rộng X của một vật. TaperSpacing thay đổi bước theo tỉ lệ vật.
5. Với một đá Lamynus tại gốc, bật GemTops để đặt mặt bàn trên đường thay cho đai đá. Enter tạo bản sao, Esc hủy.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `Mode=` | Theo | count | count, spacing, fixed, gem_size |
| `Count=` | Số bản sao | 10 | 1 … 1000 |
| `Spacing=` | Khoảng cách | 2 | 0.05 … 100 |
| `EndScale=` | Tỉ lệ cuối | 100 | 1 … 500 |
| `Rotation=` | Xoay dần tới | 0 | -720 … 720 |
| `Direction=` | Hướng vật | cplane | cplane, f4, down, object |
| `GemTops=` | Đặt mặt bàn đá trên đường | No |  |
| `StartPosition=` | Vị trí đầu | 0 | 0 … 99.9 |
| `EndPosition=` | Vị trí cuối | 100 | 0.1 … 100 |
| `Roll=` | Góc quay | 0 | -360 … 360 |
| `ZOffset=` | Dịch theo pháp tuyến | 0 | -100 … 100 |
| `StartScale=` | Tỷ lệ đầu | 100 | 1 … 500 |
| `Mirror=` | Đối xứng tỷ lệ và góc tại giữa | No |  |
| `TaperSpacing=` | Thay đổi bước theo kích thước | No |  |
| `Flip=` | Lật hướng | No |  |
