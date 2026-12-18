# Theme A′ "Rạp tối cam đồng" — đặc tả đợt 0 (18/12/2026)

Kế hoạch: PLAN_THEME_WEBAPP_1812.md mục 7 (Saint duyệt 18/12/2026).
Đợt 4 (hoàn thiện sau dùng thật) để sau: thanh đáy, hash route, phím tắt,
tắt đèn, D-pad, lịch sử /lite phía máy chủ, font nhúng.

## Kiểm kê field API thật (đo live 18/12/2026, /api/home 70 thẻ)
- Film: `url, title, poster, badge, imdb` — KHÔNG có năm/thể loại riêng.
  badge 65/70 (mẫu "Full", "Tập N", hoặc chuỗi dài
  "Tập 108 • 21 phút/tập • Vietsub • Trung Quốc • 2023 • Hành động…"),
  poster 70/70, imdb có giá trị 48/70, chip trang chủ 70/70.
- Meta thẻ chỉ từ dữ liệu thật: huy hiệu = phần đầu badge (Full/Tập N),
  meta = phần còn lại của badge + IMDb nếu có. Không bịa năm.
- FilmDetail: `url, title, otherTitle, poster, description, info, groups, seasons`.
  info là chuỗi meta sẵn của nguồn → tách "•" thành nhãn.
- Server: `label, type` (embed/m3u8/kk-*/nc-*/page…). Tên hiển thị tiếng
  người qua bảng ánh xạ một nơi (theme.rs phía Rust, SOURCE_NAMES phía SPA).
- Tên nguồn người đọc: bảng ánh xạ theo host (theme.rs `source_name`),
  ẩn tên miền kỹ thuật trên thẻ chính.

## Token A′ + tương phản đo số (WCAG, tính 18/12/2026)
| Cặp | Tỉ lệ | Chuẩn |
|---|---|---|
| text #f5f2ec / bg #0b0b0f | 17,58 | AA |
| text / surface #15151c | 16,26 | AA |
| muted #a8a29e / bg | 7,79 | AA |
| muted / surface | 7,20 | AA |
| muted / surface-2 #1c1c26 | 6,70 | AA |
| accent #fb923c / bg | 8,68 | AA |
| accent / surface | 8,03 | AA |
| trắng / nút chính #c2410c | 5,18 | AA (không dùng trắng/#ea580c = 3,56) |
| danger #f87171 / bg | 7,10 | AA |
| ok #4ade80 / bg | 11,27 | AA |
| viền control #78716c / bg·s·surface-2 | 4,09 · 3,79 · 3,52 | ≥3:1 non-text |
| huy hiệu trắng / đen alpha 0,72 (poster trắng nhất) | ≈9,29 | AA |
Viền trang trí #262633 chỉ chia khối, không làm viền control.
#ea580c chỉ đồ họa/chữ lớn (logo, điểm nhấn), không nền nút chữ nhỏ.

## Baseline tốc độ (live trước theme, ấm/cache)
- /api/home ấm ≈0,9 ms (17.024 B, cache 600 s); lượt lạnh 741 ms.
- `/` 20.811 B ≈0,7 ms; /lite 18.782 B ≈1,1 ms (localhost Oracle).
- Ngân sách: HTML bản đầy đủ ≤ +15 KB so baseline; không request ngoài
  (favicon/manifest cùng máy chủ); trang chủ ấm không chậm hơn baseline.

## Wireframe chốt (320/360/390/820/1280)
- Header dính mỏng: logo lục giác + MTV (nút về trang chủ) · ô tìm co giãn ·
  nút Lọc · Lịch sử (chữ, ẩn trên ≤480 thành biểu tượng ☰? không: giữ chữ
  "Lịch sử" gọn) · menu phụ ⋯ (Bản cho máy cũ / Đăng xuất).
  Mobile 320: logo 32 + tìm co + Lọc + ⋯; Lịch sử vào menu phụ ở ≤560.
- Panel lọc: khối dưới header (không trong header dính), mở/đóng bằng nút
  Lọc (aria-expanded), Esc đóng + trả focus nút Lọc, Áp dụng chạy lọc và
  đóng panel (mobile), chọn nguồn trong panel; chip trạng thái dưới header
  khi có tiêu chí (kể cả giới hạn nguồn khi tìm/lọc).
- Lưới một hệ auto-fill/minmax: thẻ min 132px desktop, 104px ≤640;
  cột kỳ vọng: 320→2–3, 390→3, 768→5, 820→5, 1024→6–7, 1280→8, 1440→8 (trần 1320).
- /lite: nền đặc #0b0b0f, header dính -webkit-sticky, chạm ≥44px,
  input/select 16px, safe-area, cấm aspect-ratio/focus-visible/inset/
  clamp/min/max/:is/:where trong CSS lite (grep kiểm chứng).

## Máy trạng thái chip lọc (không đổi schema hash #browse?...)
Trạng thái = {site,kind,genre,country,year} trong select + hash.
- Chọn tiêu chí trong panel → chip xuất hiện sau Áp dụng (browse thành công).
- Bỏ chip × → xóa đúng tiêu chí đó, chạy lại browse trang 1, hash cập nhật.
- Xóa hết → xóa 4 tiêu chí (giữ nguồn), về trang chủ, hash xóa.
- Đổi nguồn → syncFilters nạp lại danh mục nguồn mới, tiêu chí không thuộc
  nguồn mới bị fillSelect loại (value=''), chip tương ứng biến mất khi áp dụng.
- Reload với hash #browse?... → khôi phục select + browse + chip.
- Back/Forward: hashchange → nếu #browse? khôi phục + browse; hash rỗng →
  trang chủ. (pushState khi browse thay replaceState cũ để Back có nghĩa;
  vẫn cùng schema hash.)
- Hash sai/thiếu site → bỏ qua, trang chủ. Đang tải: nút Áp dụng disabled,
  aria-busy vùng kết quả, skeleton sau trễ 180 ms chống nhấp nháy.
