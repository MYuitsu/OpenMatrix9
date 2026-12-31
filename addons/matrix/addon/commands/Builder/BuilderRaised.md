# Raised Band

Nhẫn chữ nổi / chìm: chữ hoặc đường cong kín chạy quanh đai nhẫn.

- **Mã lệnh:** `BuilderRaised`
- **Vị trí:** menu Builder, ô số 6
- **Icon:** `Resources/icons/builder-minimal/BuilderRaised.svg`
- **Gọi bằng dòng lệnh:** `BuilderRaised`, `RaisedBand`, `gvBuilderRaisedBand`
- **Cách chạy:** từng bước trên dòng lệnh, kèm bảng BUILDERS; Enter để tạo, Esc để huỷ

## Cách dùng

1. Chọn Ring Rail hoặc cỡ nhẫn (và đường cong kín tuỳ chọn).
2. Hoặc bật Pick Surface và chọn một mặt NURBS chưa cắt.
3. Gõ chữ và chỉnh lề, bấm Update Text rồi Update Ring. Chiều cao âm trên mặt riêng tạo khối cắt.
4. Enter.

## Tuỳ chọn (lệnh phụ)


| Dòng lệnh | Ý nghĩa | Mặc định | Khoảng |
|---|---|---|---|
| `PickSurface=` | Chọn mặt | No |  |
| `SizeSystem=` | Hệ cỡ nhẫn | us | us, iso, diameter |
| `RingSize=` | Cỡ nhẫn | 7 | 0 … 80 |
| `ShankProfile=` | Tiết diện đai | comfort | comfort, flat, d, bevel |
| `TextProfile=` | Tiết diện chữ | flat | flat, dome, bevel |
| `Font=` | Phông chữ | Arial | Arial, Arial Black, Bahnschrift, Calibri, Cambria, Georgia, Impact, Segoe UI, Tahoma, Times New Roman, Verdana, single_stroke |
| `FontName=` | Phông khác |  |  |
| `Bold=` | Chữ đậm | No |  |
| `Italic=` | Chữ nghiêng | No |  |
| `Width=` | Rộng đai | 5 | 1 … 20 |
| `Height=` | Dày đai | 2 | 0.5 … 10 |
| `Text=` | Chữ trên đai | Lamynus |  |
| `TextEdgeOffset=` | Cách mép đai | 0.6 | 0 … 8 |
| `TextRaisedHeight=` | Cao nổi (+)/chìm (-) | 0.6 | -2 … 3 |
| `CenterText=` | Căn giữa chữ | Yes |  |
| `ShowGuide=` | Hiện khung UV | No |  |
