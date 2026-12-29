---
name: openmatrix9-rings
description: Dựng, sửa hoặc chọn cách dựng nhẫn trong OpenMatrix9 theo ni, vai, ổ đá và tiết diện. Dùng cho nhẫn trơn, cưới, solitaire, halo, eternity, signet và nhẫn cặp. Kết hợp openmatrix9-ring-from-image khi có ảnh.
---

# Nhẫn

Đọc [quy tắc chung](../openmatrix9-command-selection/references/jewelry.md) trước khi dựng. Với ảnh hoặc phiếu đá, dùng thêm [nhẫn từ ảnh](../openmatrix9-ring-from-image/SKILL.md). Các tuyến dưới đây là gợi ý cho OM9. Xác nhận lệnh và kết quả theo phiên.

## Chốt lòng nhẫn trước

- Ghi hệ ni hoặc đường kính trong, mặt phẳng lòng, trục ngón, vị trí đỉnh và đáy. Với lòng tròn, đường kính bằng chu vi trong chia π. Đừng suy hệ ni từ một con số đứng riêng. Khi thiếu số đo, giữ ni như tham số và ghi giả định cho bản nháp.
- Tạo đường lòng bằng `BuilderRingRail` khi cần hệ ni hoặc `CurveCircleCenterRadius` khi đã biết tâm và bán kính. Nếu có rail cũ cần giữ, kiểm tra lời nhắc thay thế. Tách đường lòng, đường ngoài, đường tâm tiết diện và đường qua tâm đá.
- Với nhẫn cặp, ghi ni, bề rộng, độ dày và số đá từng chiếc. Dùng chung họa tiết khi phù hợp. Tính lại nhịp trên từng cỡ.

## Chọn đường dựng ngắn nhất đáp ứng đầu ra

| Mẫu | Cách dựng | Phép kiểm quyết định |
|---|---|---|
| Đai trơn đều | `SolidTube` cho tiết diện chữ nhật tròn xoay. Với dây tròn, dùng `SolidTorus` theo bán kính tâm dây. Với lòng bo và mặt cong riêng, giữ tiết diện rồi dùng `SurfaceRevolve`. | Cắt qua trục. Đo lòng nhỏ nhất, hai mép và bề rộng dọc trục. Kiểm tra loại đầu ra sau Revolve. |
| Vai thuôn hoặc vai tách | `BuilderProfilePlacer` đặt tiết diện đáy, hông, vai và đỉnh. `SurfaceSweepSweep1Rail` khi một ray đủ. Thêm `BuilderOutsideRingRail` và `SurfaceSweepSweep2Rails` khi hai biên cùng quyết định hình. Dựng riêng từng nhánh ở vai tách. | Căn hướng, điểm nối và seam. Kiểm giữa các tiết diện để phát hiện chỗ lõm hay xoắn. Chỉ dùng `Sweep2History` cho trường hợp hỗ trợ, kiểm lại sau sửa nguồn. |
| Solitaire, halo, chùm | Định tâm và cao độ gờ đá chủ trước. Dùng `BuilderHead` cho ổ chấu, `BuilderBezel` cho vành ôm, `BuilderHalo` cho quầng, `BuilderClusterBuilderOld` cho cụm nhiều tầng. | Kiểm mặt cạnh qua đá chủ, khoảng dưới chóp đá, liên kết chân ổ với vai và chiều cao so với lòng. Kiểm đá phụ khi đổi đá chủ. |
| Eternity, nửa vòng | `BuilderEternity` nếu cần cả vòng theo kiểu kênh mà lệnh hỗ trợ. Khi cần giữ từng vị trí, đặt giới hạn trên đường tâm đá rồi dùng `BuilderGemOnCrv` hoặc `BuilderGemListOnCrv`. | Kiểm khe tại mối khép hoặc hai đầu, cặp chấu cuối, đáy dao. Không lặp viên tại 360°. |
| Nhẫn mặt ấn, nhẫn lớp, chữ nổi | Xét `BuilderSignet`, `BuilderAwardRingBuilder` hoặc `BuilderRaised` đúng kiểu. Dùng `TextOnCurve` khi cần chữ chạy theo đường. | So mặt ấn, bo vai, đáy và chiều đọc. Xác định chữ cần đọc trên nhẫn hay trên dấu in. |

**Đổi ni.** Thử `BuilderResize` trên phần thân kim loại và rail nguồn khi phù hợp. Giữ đá theo kích thước thật, đặt lại ổ, hàng đá và dao. Khi cần tự cập nhật, thử thay ni trên bản thử, kiểm đỉnh và đáy, hoàn tác rồi kiểm lại liên kết sau mở. Chỉ còn đường dựng thì ghi rõ các bước phải chạy lại.

**Ví dụ.** Lòng Ø17 mm, dây tròn Ø2 mm, đai đều. Bán kính đường tâm là 9,5 mm, bán kính dây 1 mm, đường kính ngoài dự kiến 21 mm. Nếu yêu cầu chỉ Curve, dừng ở đường chuẩn và tiết diện.

**Tra cứu theo trang PDF.** A 87–88, 180–187, 193–195, 201–203, 234–236. B 116–127, 134–143, 176–197, 203–207, 243–262. C 22–26, 88–90. R 57–67, 93–96. Mã sách ở [bảng chọn lệnh](../openmatrix9-command-selection/references/selection.md).
