# Award Ring Top

Mặt nhẫn kỷ niệm 3 bước: khung trên/trong, mặt vát hoặc starburst + bezel khía, chữ và đá giữa.

- **Mã lệnh:** `BuilderAwardRingBuilder`
- **Vị trí:** menu Builder, ô số 7
- **Icon:** `Resources/icons/builder-minimal/BuilderAwardRingBuilder.svg`
- **Gọi bằng dòng lệnh:** `BuilderAwardRingBuilder`, `AwardRing`, `gvAwardRing`, `AwardRingBuilder`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn signet (tuỳ chọn).
2. Chỉnh bước 1 Biên dạng và kích thước, bước 2 Tiết diện, tia và viền, bước 3 Chữ và họa tiết.
3. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `OuterRail=` | Viền ngoài | oval | oval, cushion, rect, round, octagonal |
| `InnerRail=` | Viền trong | oval | oval, round, cushion, rect |
| `OuterX=` | Kích thước X | 14 | 2 … 40 |
| `OuterY=` | Kích thước Y | 12 | 2 … 40 |
| `OuterZ=` | Cao Z ngoài | 2 | 0.2 … 10 |
| `ZOffset=` | Dịch Z | 0 | -5 … 10 |
| `InnerX=` | Rộng trong X | 10 | 1 … 35 |
| `InnerY=` | Dài trong Y | 8 | 1 … 35 |
| `InnerZ=` | Cao trong Z | 1.2 | 0 … 10 |
| `Bevel=` | Vát vào | 1.5 | 0 … 10 |
| `BevelHeight=` | Cao vát | 1.2 | 0 … 10 |
| `TopMode=` | Kiểu mặt trên | profile | profile, starburst |
| `BaseProfile=` | Tiết diện đáy | flat | flat, dome, bevel, step |
| `StarburstCount=` | Số tia Starburst | 16 | 4 … 48 |
| `StarInnerHeight=` | Cao đỉnh trong | 0.4 | -2 … 5 |
| `StarOuterHeight=` | Cao đỉnh ngoài | 0.1 | -2 … 5 |
| `Bezel=` | Thêm Bezel | No |  |
| `BezelShape=` | Kiểu mặt Bezel | flat | flat, round, bevel |
| `BezelWidth=` | Rộng Bezel | 1.6 | 0.3 … 6 |
| `BezelHeight=` | Cao Bezel | 1 | 0.2 … 6 |
| `Flutes=` | Khía Flutes | No |  |
| `FluteShape=` | Kiểu rãnh Flutes | square | square, round, v |
| `FlutesCount=` | Số rãnh Flutes | 24 | 4 … 72 |
| `FlutesWidth=` | Rộng rãnh | 0.4 | 0.1 … 3 |
| `FlutesHeight=` | Sâu rãnh | 0.5 | 0.1 … 3 |
| `FlutesZAngle=` | Xoay Z rãnh | 0 | -60 … 60 |
| `FlutesXAngle=` | Nghiêng X rãnh | 0 | -45 … 45 |
| `FlutesZOffset=` | Dịch Z rãnh | 0 | -2 … 2 |
| `ArtworkMode=` | Dùng hình vẽ (Artwork) | No |  |
| `AwardText=` | Chữ mặt nhẫn |  |  |
| `Font=` | Phông chữ | Arial | Arial, Arial Black, Bahnschrift, Calibri, Cambria, Georgia, Impact, Segoe UI, Tahoma, Times New Roman, Verdana, single_stroke |
| `FontName=` | Phông khác |  |  |
| `Bold=` | Chữ đậm | No |  |
| `Italic=` | Chữ nghiêng | No |  |
| `TextProfile=` | Mặt cắt chữ | flat | flat, dome, bevel |
| `Orientation=` | Hướng chữ | normal_top | normal_top, normal_bottom, mirror_top, mirror_bottom |
| `TextHeight=` | Cao chữ | 0.4 | -2 … 3 |
| `MirrorAngle=` | Đối xứng góc chữ | No |  |
| `TextStartAngle=` | Góc bắt đầu | -60 | -180 … 180 |
| `TextEndAngle=` | Góc kết thúc | 60 | -180 … 180 |
| `TextTopOffset=` | Cách mép trong | 0 | -3 … 3 |
| `TextBottomOffset=` | Cách mép ngoài | 0 | -3 … 3 |
| `LeftTextOffset=` | Bù góc trái | 0 | -45 … 45 |
| `RightTextOffset=` | Bù góc phải | 0 | -45 … 45 |
| `Stone=` | Đá giữa (0 = không) | 0 | 0 … 20 |
| `Union=` | Gộp vào signet đã chọn | No |  |
