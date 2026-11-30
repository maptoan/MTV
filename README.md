# MTV

![MTV](design/banner-1280.png)

> **Ghi nhận nguồn gốc & bản quyền (GNU GPL-3.0):** Dự án [`maptoan/MTV`](https://github.com/maptoan/MTV) được fork và phát triển tiếp từ mã nguồn mở gốc [`conbangtv/ChimToTV`](https://github.com/conbangtv/ChimToTV) của tác giả **Circling5714** theo giấy phép GNU GPL-3.0. Toàn bộ liên kết tải, tài liệu hướng dẫn và luồng tự cập nhật trong bản dựng này thuộc về **`maptoan/MTV`**.

App Android TV xem phim hoạt hình 3D (và phim bộ / phim lẻ ở phimmois.fun) từ trang web bằng remote hoặc bàn phím. Từ 2.4 dùng tốt cả trên điện thoại Android, cầm dọc hay ngang — xem [Điện thoại Android](#điện-thoại-android-từ-24).
Dữ liệu (danh sách phim, tập, server) đọc trực tiếp từ trang, nên trang đổi tên miền chỉ cần sửa link trong **Cài đặt**.
Từ 2.20 (iPad / iPhone / Mac 1.20, Windows 1.18, Linux 1.4) có thêm mục **Truyền hình · Radio** — xem kênh / nghe đài từ danh sách
M3U bạn tự thêm, xem [Truyền hình · Radio](#truyền-hình--radio-từ-220--ipad--iphone--mac-120--windows-118--linux-14).

**Bản mới nhất:** [tải APK trên GitHub Releases](https://github.com/maptoan/MTV/releases/latest) ·
[nhật ký phiên bản](CHANGELOG.md). Từ bản 1.3 app tự cập nhật.

**Cài nhanh trên Android TV:** mở app **Downloader** (AFTVnews) trên tivi, nhập mã **`1806154`** — xem
[Cài trên Android TV bằng Downloader](#cài-trên-android-tv-bằng-downloader).

**Bản iPad / iPhone** (iOS / iPadOS 15+, cài bằng TrollStore): **sắp có** — bản thử Beta đã chạy xong, đang chờ cài thử trên máy thật rồi mới phát hành (xem mục [Bản iPad](#bản-ipad)). TV và iPad / iPhone đồng bộ được với nhau — xem [Đồng bộ trong nhà](#đồng-bộ-trong-nhà-từ-22).

**Bản Windows** (Windows 10 / 11, một tệp `.exe` chạy ngay): [tải bản mới nhất](https://github.com/maptoan/MTV/releases/download/mtv_windows/MTV-Windows.exe)
(link cố định) · [release `win-v1.22`](https://github.com/maptoan/MTV/releases/tag/win-v1.22)
— xem mục [Bản Windows](#bản-windows). Đồng bộ được với TV và iPad / iPhone.

**Bản Mac** (macOS 12+, máy Intel và chip Apple): [tải bản mới nhất](https://github.com/maptoan/MTV/releases/download/mtv_macos/MTV-Mac.zip) (link cố định) · [release `mac-v1.28`](https://github.com/maptoan/MTV/releases/tag/mac-v1.28) — xem mục [Bản Mac](#bản-mac).

**Bản Linux** (Ubuntu 22.04+ / Linux Mint 21+ / Debian 12+, máy 64-bit, tệp `.deb`): [tải bản mới nhất](https://github.com/maptoan/MTV/releases/download/mtv_linux/MTV-Linux.deb) (link cố định) · [release `linux-v1.8`](https://github.com/maptoan/MTV/releases/tag/linux-v1.8) — xem mục [Bản Linux](#bản-linux). Đồng bộ được với TV, iPad / iPhone, Windows và Mac.

**Mã nguồn mở:** giấy phép GPL-3.0 — xem [Giấy phép](#giấy-phép).

**Liên hệ** (góp ý, báo lỗi, hỏi đáp): [github.com/maptoan/MTV/issues](https://github.com/maptoan/MTV/issues) — trong app: **Cài đặt** →
**Liên hệ**.

**Dùng app nghĩa là bạn đồng ý với [Miễn trừ trách nhiệm & quyền riêng tư](#miễn-trừ-trách-nhiệm--quyền-riêng-tư)** — app
không lưu trữ hay phát tán phim; mọi nội dung thuộc các trang web bên thứ ba.

## Miễn trừ trách nhiệm & quyền riêng tư

*Bản 1 – 11/2026. Cùng nội dung hiện trong app: lần đầu mở app (từ TV 2.14 / iPad 1.14 / Windows 1.11, kể cả máy cập nhật từ
bản cũ) phải chọn «Đồng ý» mới vào, «Thoát» là đóng app; xem lại ở **Cài đặt → Liên hệ → Miễn trừ trách nhiệm & quyền riêng tư**.*

1. **App chỉ là trình xem.** MTV là ứng dụng miễn phí giúp xem các trang phim công khai trên Internet bằng remote hoặc
   màn hình cảm ứng. App không lưu trữ, không tải lên, không sở hữu và không phát tán phim, hình ảnh hay phụ đề nào. Mọi nội
   dung do các trang web bên thứ ba cung cấp và nằm trên máy chủ của họ.
2. **Bản quyền thuộc chủ sở hữu.** Tên phim, hình ảnh, video và nhãn hiệu thuộc về chủ sở hữu hợp pháp. MTV không
   liên kết với, không được tài trợ hay bảo trợ bởi trang web, hãng phim hay nhà phát hành nào. Chủ sở hữu muốn app ngừng hỗ
   trợ một trang, xin liên hệ ở mục 9.
3. **Người dùng tự chịu trách nhiệm.** Bạn tự chọn trang để xem và tự tuân thủ pháp luật về bản quyền, sử dụng Internet nơi
   bạn sinh sống. Khi có thể, hãy ủng hộ nhà sản xuất bằng cách xem trên nền tảng chính thức.
4. **Trang bên thứ ba.** Nhà phát triển không kiểm soát và không chịu trách nhiệm về nội dung, quảng cáo, đường dẫn hay mức độ
   an toàn của các trang bên thứ ba. App có lọc quảng cáo nhưng không bảo đảm chặn hết.
5. **Tính năng mạng.** Proxy SOCKS5 / Shadowsocks, Vượt chặn nhà mạng và DNS mã hoá là công cụ kết nối nhằm bảo vệ quyền riêng
   tư và khắc phục lỗi kết nối. App không cung cấp máy chủ proxy. Bạn tự chịu trách nhiệm dùng các tính năng này đúng pháp luật
   và đúng điều khoản của nhà mạng / nhà cung cấp máy chủ.
6. **Dữ liệu và quyền riêng tư.** App không có tài khoản, không thu thập hay bán dữ liệu cá nhân, không gắn công cụ theo dõi.
   Lịch sử xem, hồ sơ người xem và cài đặt chỉ lưu trên thiết bị; «Đồng bộ trong nhà» truyền thẳng giữa các máy trong mạng
   nhà. App chỉ kết nối tới: các trang phim bạn chọn; GitHub để kiểm tra bản mới; dịch vụ DNS mã hoá (NextDNS, Cloudflare,
   Google — tắt được trong Cài đặt); Cloudflare khi bạn bấm «Kiểm tra proxy». DNS mã hoá mặc định dùng hồ sơ NextDNS riêng
   của app, không lưu nhật ký truy cập.
7. **Không bảo đảm.** App được cung cấp miễn phí, «nguyên trạng», không kèm bảo đảm nào. Trang phim có thể đổi, ngừng hoạt
   động hoặc bị chặn bất cứ lúc nào. Ở mức tối đa pháp luật cho phép, nhà phát triển không chịu trách nhiệm cho thiệt hại phát
   sinh từ việc dùng app.
8. **Trẻ em.** Hồ sơ trẻ em và giới hạn giờ xem chỉ hỗ trợ cha mẹ, không thay thế sự giám sát của người lớn. Nội dung từ trang
   bên thứ ba có thể không phù hợp với trẻ.
9. **Liên hệ.** Góp ý, báo lỗi hoặc yêu cầu về bản quyền: [github.com/maptoan/MTV/issues](https://github.com/maptoan/MTV/issues).

*Tiếp tục sử dụng app nghĩa là bạn đồng ý với các điều trên.*

Cho người sửa code: nội dung nằm ở `Disclaimer.kt` (TV, màn `DisclaimerActivity`), `Core/Disclaimer.swift` + `UI/DisclaimerView.swift`
(iPad, `DisclaimerGate` phủ toàn màn), `Core/Disclaimer.cs` + `MainWindow.ShowDisclaimer` (Windows) và mục này — sửa thì sửa cả 4
chỗ. Sửa nội dung đáng kể thì tăng `VERSION` / `version` / `Version`: mọi máy hiện lại màn «Trước khi bắt đầu» một lần. Cờ đã
đồng ý: khoá `disclaimer_v` (theo từng máy, không đồng bộ); hỏi «Ai đang xem?» và hỏi cập nhật chờ sau khi đồng ý.

## Trang chủ tổng hợp (từ 2.8 / iPad 1.8 / Windows 1.5)

Mặc định trang chủ không chỉ lấy phim của trang đang dùng mà lấy phim mới từ **mọi trang trong danh sách** (KKPhim, NguonC,
VSMOV, CLB Phim Xưa + trang đang dùng / xem gần đây), gộp phim trùng giữa các trang và xếp hàng theo lịch sử xem của **từng
người xem**:

- **Có tập mới** — phim theo dõi, và cả phim đang xem dở (xem trong 30 ngày) vừa ra tập mới ở bất kỳ trang nào (nhãn «có ở
  nguonc» khi tập mới nằm ở trang khác). Mở phim / xem tập mới là thôi báo.
- **Xem tiếp**, **Giống «phim vừa xem»**, **Vì … hay xem <thể loại>**, **<loại phim hay xem> mới cập nhật · mọi nguồn**,
  **Thuyết minh mới** (khi từ nửa số lần mở tập gần đây là bản thuyết minh / lồng tiếng), **Mới cập nhật · mọi nguồn**,
  **Phim lẻ mới**. Người chưa xem gì: chọn vài chủ đề (Hoạt hình Trung Quốc, Kiếm hiệp, Phim Hàn…) — từ 2.9 mỗi chủ đề chọn
  là một hàng tự thêm, vẫn còn sau khi đã có lịch sử.
- Mỗi hàng một dòng, ô cuối **Xem thêm** mở cả hàng (Back / Esc quay lại đúng ô). Phim có ở nhiều trang ghi «N nguồn»; trang
  phim có nút **Nguồn: … ▾** để mở phim ở trang khác.
- **Hàng vuốt ngang** (điện thoại / iPhone cầm dọc từ 2.8.1 / iPad 1.8.1; TV, màn ngang, iPad, Windows từ 2.10 / iPad 1.10 /
  Windows 1.7): mỗi hàng là một dải — thấy trọn vài phim và một phần phim kế, tới 12 phim một dải; cuối dải có ô «Xem thêm» hẹp
  (remote / bàn phím), **Xem thêm ›** bên phải tên hàng (chạm / chuột; TV không có). Remote / bàn phím: ◄ ► đi trong dải (cuối
  dải đứng yên, ◄ ở phim đầu ra menu bên trái), ▲ ▼ sang dải khác. Windows: nút ‹ › khi rê chuột, Shift + lăn chuột cuộn dải.
- **Sửa nhanh ngay trên trang chủ** (từ 2.10 / iPad 1.10 / Windows 1.7): TV nhấn **Menu** (hoặc giữ OK) trên một phim của hàng
  / ô «Xem thêm»; iPad / iPhone giữ ngón trên phim, tên hàng hoặc ô «Xem thêm»; Windows nhấn phải / phím Menu / M → **Ẩn hàng
  này**, **▲ chuyển lên / ▼ chuyển xuống** (qua hàng đang hiện kề nó), «Các hàng trên trang chủ…», «Nguồn cho trang chủ…». Hộp xoá
  phim ở «Xem tiếp» trên TV có nút «Ẩn hàng này». Hồ sơ trẻ em cần mã PIN phụ huynh.
- Trang lỗi / chậm: mỗi trang chờ tối đa 6 giây rồi dùng bản lưu (dưới 24 giờ); trang về muộn thì trang chủ tự cập nhật (giữ ô
  đang chọn); lỗi 3 lần liền thì tạm nghỉ trang đó 30 phút (rồi 2 giờ, 6 giờ). Dòng nhỏ bên phải tiêu đề ghi «Cập nhật lúc …»,
  «lỗi: …», «tạm nghỉ: …», «chậm, dùng bản lưu: …». **Cài đặt → Trang chủ → Thử lại ngay** bỏ tạm nghỉ.
- Mở app là hiện ngay trang chủ lần trước của người xem, rồi mới làm mới.
- **Cài đặt → Trang chủ** (riêng từng người): **Tổng hợp mọi nguồn** / **Theo trang đang dùng** (kiểu cũ, như trước 2.8).
- **Hồ sơ trẻ em** (cùng chỗ; tắt cần mã PIN phụ huynh nếu đã đặt): trang chủ luôn kiểu tổng hợp nhưng chỉ có hoạt hình hợp trẻ
  em — Hoạt hình thiếu nhi, gia đình, lồng tiếng, gợi ý theo lịch sử chỉ lấy hoạt hình; bỏ phim 18+, kinh dị, hình sự, chiến
  tranh và tên phim ma. Chỉ lọc trang chủ (tìm kiếm, mục của trang vẫn như cũ) — muốn khoá chặt hơn thì dùng
  [Giới hạn giờ xem](#giới-hạn-giờ-xem-từ-21) và mã PIN người xem.
- **Các hàng trên trang chủ** (từ 2.9 / iPad 1.9 / Windows 1.6; Cài đặt → Trang chủ → «Các hàng trên trang chủ…», riêng từng
  người xem):
  - bật / tắt từng hàng — hàng tắt thì không tải; **▲ ▼** đổi thứ tự. «Có tập mới» và «Xem tiếp» chỉ bật / tắt, luôn ở đầu
    trang;
  - **＋ Thêm hàng…** (tối đa 6): chủ đề có sẵn, hoặc tự chọn **loại phim + nước + thể loại + ngôn ngữ** (vd «Hoạt hình Nhật Bản
    · viễn tưởng»). Phim lấy từ KKPhim (không có thì VSMOV), phim cùng tên ở trang khác tự gộp vào. Hàng mới đứng sau «Xem
    tiếp», đổi chỗ được, ✕ để xoá;
  - **Mặc định** / **Khôi phục mặc định**: trả thứ tự cũ và bật lại mọi hàng, giữ hàng tự thêm;
  - hồ sơ trẻ em: chỉ các hàng hoạt hình, sửa cần mã PIN phụ huynh (nếu đã đặt). Cài đặt các hàng không đồng bộ giữa TV và
    iPad / Windows.
- **Nguồn cho trang chủ** (từ 2.10 / iPad 1.10 / Windows 1.7; Cài đặt → Trang chủ → «Nguồn cho trang chủ…», riêng từng người
  xem): bật / tắt KKPhim, NguonC, VSMOV, CLB Phim Xưa và «trang đang dùng + trang xem gần đây». Còn một nguồn thì không tắt được;
  tắt hết (vd nguồn còn bật bị xoá khỏi danh sách trang) thì coi như bật hết. Tắt KKPhim thì các hàng lọc theo thể loại / nước lấy
  từ VSMOV. Phim theo dõi vẫn báo tập mới.

## Phim liên quan (từ 2.12 / iPad 1.12 / Windows 1.9)

Trang phim (bấm vào một phim bất kỳ) có thêm các hàng vuốt ngang:

- **Cùng bộ** — các phần / mùa khác và phim ngoại truyện của cùng bộ (vd «Đấu Phá Thương Khung» Phần 1–5, «… 2: Ngừng Chiến»,
  bản người đóng), xếp theo số phần. App tìm theo tên gốc (bỏ «Phần N / Season / Mùa», năm, «– 20 Tập», phần sau dấu «:») trên
  trang của phim và KKPhim, bỏ phim trùng ở nguồn khác.
- **Cùng thể loại** — cùng loại phim + nước + thể loại đặc trưng nhất (lấy từ KKPhim, không có thì VSMOV), bỏ phim đang xem và các
  phần cùng bộ, phim chưa xem lên trước. Hồ sơ trẻ em chỉ hiện hoạt hình.

**Phim lẻ**: các hàng nằm ngay dưới nút «Xem phim». **Phim bộ**: ở cuối danh sách tập; nút «Liên quan ▼» (iPad: «Phim liên
quan ▼», Windows: «▼ Phim liên quan») nhảy thẳng xuống, chọn sẵn phim đầu. Phim ở trang khác ghi tên trang ở góc. Trên TV, đang
chọn trong hàng liên quan thì dòng phía trên lưới ghi tên hàng. Các hàng tải sau khi trang phim đã hiện. Chưa có «cùng đạo diễn /
diễn viên»: các nguồn (KKPhim, VSMOV, NguonC, ophim) chỉ tìm được theo tên phim.

## Điểm IMDb (từ 2.15 / iPad 1.15 / Windows 1.12)

Điểm lấy từ dữ liệu KKPhim (phimapi.com có sẵn điểm + số lượt chấm IMDb của khoảng 60% phim lẻ; hoạt hình Trung Quốc rất ít) — app
không gọi IMDb. Phim dưới 100 lượt chấm coi như chưa có điểm.

- **Thẻ phim**: nhãn vàng «IMDb 8.5» ở góc dưới bên phải (phim nguồn KKPhim). **Trang phim** KKPhim: «IMDb 8.7 (448 nghìn lượt chấm)».
- **Menu «Điểm IMDb cao»** (sau «Phim theo dõi»): hàng Phim lẻ, Phim bộ, Phim Hàn Quốc, Phim Âu Mỹ, Phim Trung Quốc, Hoạt hình — mỗi
  hàng 60 phim, xếp theo điểm có trọng số (như Top 250 của IMDb: phim ít lượt chấm bị kéo về điểm trung bình nên 9,4 điểm từ 1.200
  lượt không vượt 8,6 điểm từ 2 triệu lượt). API KKPhim không sắp theo điểm và kho quá lớn (≈ 26 nghìn phim) để TV tự quét hết, nên
  app xếp trong vài trăm phim mới cập nhật mỗi nhóm. Hồ sơ trẻ em chỉ thấy hàng Hoạt hình. Lần đầu mở mất ~20 giây trên TV box,
  sau đó lưu 12 giờ.
- **Danh mục KKPhim** (Phim bộ, Phim lẻ, thể loại, quốc gia…): nút «Mới cập nhật» / «Điểm IMDb cao» ở đầu mục — «Điểm IMDb cao» xếp
  ≈ 320 phim mới cập nhật của mục theo điểm (từ 1.000 lượt chấm).

## Truyền hình · Radio (từ 2.20 / iPad · iPhone · Mac 1.20 / Windows 1.18 / Linux 1.4)

Mục **Truyền hình · Radio** trong menu: xem kênh truyền hình và nghe radio từ **danh sách M3U / M3U8 mà bạn có quyền xem** — app
**không kèm sẵn kênh nào**. Cách dùng và dữ liệu giống bản Legacy (iOS 6); giao diện theo kiểu của từng bản.

- **Thêm danh sách:** dán địa chỉ (http / https) — **dán được nhiều địa chỉ một lần, mỗi dòng một danh sách** (từ 2.21 / 1.21 / 1.19 / 1.5; địa chỉ đã có tự bỏ qua) — hoặc thêm tệp `.m3u` — tivi: «Thêm danh sách kênh» → «Gửi từ điện thoại / máy
  tính (cùng Wi-Fi)», quét mã QR rồi gửi tệp hoặc dán nội dung (trang tải lên ở cổng 8795 của tivi); iPad / máy tính: chọn tệp. Có
  thể thêm nhiều danh sách và đổi qua lại; danh sách theo địa chỉ tự tải lại khi cũ (danh sách thể thao tải lại thường hơn).
- App đọc nhóm (`group-title`, `#EXTGRP`), logo, số kênh (`tvg-chno`), Referer / User-Agent riêng của luồng (`#EXTVLCOPT`,
  `địa-chỉ|Referer=…&User-Agent=…`). Kênh trùng tên trong một nhóm gộp thành nhiều nguồn (HLS trước, FLV sau, ảnh «mất tín hiệu»
  cuối). Nhận ra đài radio, kênh thiếu nhi (hồ sơ trẻ em chỉ thấy kênh thiếu nhi) và phim (VOD); bỏ mã nước đầu tên («|UK| …»).
- **Lịch phát sóng (XMLTV, cả `.xml.gz`):** theo `url-tvg` ghi trong danh sách, hoặc địa chỉ đặt trong Cài đặt của mục Truyền hình.
  Thẻ kênh có chương trình đang phát, thanh tiến độ và chương trình kế; màn lịch hôm qua / hôm nay / ngày mai; **nhắc giờ phát**
  (5 phút trước, khi app đang mở; tivi có thêm thông báo).
- **Kênh trận đấu:** giờ bóng lăn đọc từ tên kênh (giờ Việt Nam) → nhãn ĐANG ĐÁ / SẮP ĐÁ, trận đang đá và sắp đá xếp trước;
  «Nhắc lúc bóng lăn»; trận đang đá mà kênh chưa phát hình thì app tự thử lại 20 giây một lần.
- **Yêu thích**, **Kênh vừa xem** (tivi: thêm một hàng ở trang chủ), tìm theo tên hoặc số kênh — riêng theo từng người xem. Nhắc giờ
  không hiện đè lên màn «Ai đang xem?» / miễn trừ trách nhiệm.
- **Trình phát:** nguồn lỗi tự chuyển sang nguồn sau (cả kênh lỗi thì tải lại danh sách một lần); tạm dừng thì xem lùi được (nhãn
  «CHẬM», nút «Về trực tiếp»); radio hiện logo đài, tên bài đang phát (ICY) và định dạng / bitrate. Tivi phát bằng Media3 ExoPlayer,
  Windows / Linux bằng mpv, iPad / iPhone / Mac bằng AVPlayer (không phát được luồng FLV → tự chuyển nguồn khác).
- **Trên trang chủ** (từ 2.21 / iPad · iPhone · Mac 1.21 / Windows 1.19 / Linux 1.5): 4 hàng «Kênh vừa xem», «Kênh yêu thích», «Trận đang / sắp đá», «Radio» — dải thẻ kênh, bấm là phát; mặc định ngay sau «Xem tiếp», bật / tắt / đổi thứ tự trong Cài đặt → Trang chủ → «Các hàng trên trang chủ…» hoặc sửa nhanh trên hàng (tivi: Menu / giữ OK; iPad: giữ tay; máy tính: chuột phải); hàng rỗng tự ẩn; hồ sơ trẻ em không có hàng trận / radio.
- **Danh sách lớn** (Xtream vài chục nghìn kênh): tivi lưu vào SQLite, máy tính / iPad đọc trong bộ nhớ (đo trên iPhone 6s Plus:
  59 834 kênh đọc trong ~12 giây kể cả tải về, app dùng ~120 MB).
- **Phím:** tivi ▲ ▼ hoặc CH+ / CH− đổi kênh, phím số nhảy tới kênh, OK hiện nút (☰ Kênh, Tạm dừng, ☆…); Windows / Linux PgUp /
  PgDn đổi kênh, gõ số; iPad / Mac có bàn phím ↑ ↓, gõ số, Space dừng / phát.

## TubeMini (từ iPad · iPhone · Mac 1.25)

Mục **TubeMini** trong menu (ngay dưới «Truyền hình · Radio»): xem YouTube qua máy chủ TubeMini của dự án
[TubeMini](https://github.com/TubeMini/TubeMini) (Rust + yt-dlp; từ máy chủ 0.7.0 là repo riêng, ra Internet qua Cloudflare, nhiều người
dùng). App là một «app khách» theo hợp đồng `docs/API.md` của máy chủ: danh sách video là feed Atom kiểu GData, link phát / kênh theo dõi
/ lịch sử ở `/tm/v1`. Video không đi qua máy chủ — máy chủ trả playlist HLS đã lọc (tiếng gốc), đoạn video tải thẳng từ YouTube (link lấy
ở mạng nhà máy chủ phát được cả từ 4G). Mã: `ios/ConBangTV/Sources/Core/TubeMini.swift`, `UI/TubeViews.swift`; test
`ios/CoreTests/TubeMiniTests.swift`.

- **Lấy mã (từ 1.26):** mỗi máy một địa chỉ có mã thiết bị `tên-miền/u/<mã>` do bot Telegram **@tube_mini_bot** cấp. Màn cài đặt lần
  đầu có khung «Cách lấy mã qua bot Telegram»: (1) nút xanh **«Chat với bot @tube_mini_bot»** mở thẳng khung chat trong app Telegram
  (`tg://resolve?domain=tube_mini_bot`; chưa cài Telegram thì mở `t.me`) → bấm «📝 Đăng ký»; (2) chép địa chỉ bot gửi («📋 Chép địa chỉ»
  — tin tự xoá sau một lúc); (3) dán vào ô → «Lưu và kiểm tra». Lưu ý ngay dưới: mất địa chỉ → «👤 Tài khoản của tôi» → «Cấp lại mã»;
  tối đa 2 máy mỗi người (máy thứ hai «➕ Thiết bị mới», chờ duyệt); máy chủ chỉ nhận mạng Việt Nam; máy chủ riêng trong nhà không cần
  mã. Tên nút chép đúng như bot hiện (`TubeMini_Server/server/src/bot/mod.rs`) — bot đổi thì sửa `TubeMini.botSteps` / `botNotes`.
- **Địa chỉ:** chữ dán vào được làm sạch trước (từ 1.26.1, `TubeMini.cleanAddress`: bỏ ký tự vô hình mà Telegram hay chèn khi chép
  — chúng làm mã sai → máy chủ báo 404 —, khoảng trắng, gạch nối lạ; dán cả tin của bot thì lấy từ có `/u/`; dính địa chỉ cũ thì lấy
  `http(s)://` cuối). Không cần gõ `https://` — như app TubeMini 0.7.0, địa chỉ trong nhà (IPv4, tên không dấu chấm, `.local` / `.lan` / `.home`
  / `.internal`, cổng khác 443) thêm `http://`, tên miền thêm `https://`; tên máy viết thường, mã giữ nguyên chữ hoa / thường. «Lưu và kiểm
  tra» ping `/tm/v1/ping` (báo bản máy chủ, yt-dlp, Deno); không tới được thì thử scheme còn lại, http bị chuyển sang https thì giữ https
  (POST không qua được lệnh chuyển hướng). Báo rõ 404 (mã sai / thu hồi / thiếu mã ngoài nhà), 403 (mạng nước ngoài). Không còn ô mã
  (token) / `X-Auth-Token` (máy chủ bỏ từ 0.7.0). Sửa sau bằng nút ⚙︎ (Lưu / Chat với bot Telegram / Cách lấy mã). Nhật ký che `/u/<mã>`.
- **Trang:** ô tìm (kính lúp) ngay cạnh chữ TubeMini — tìm video và kênh; chip Đã theo dõi / Phổ biến / Âm nhạc / Tin tức / Thể thao /
  Trò chơi / Phim / Lịch sử / Kênh; thẻ video 16:9 (thời lượng, vạch đã xem, kênh · lượt xem · thời gian); trang kênh có nút Theo dõi.
  Ảnh thẻ (từ 1.27): hq720 1280×720 → sddefault → hqdefault (luôn có), `ImageCache.image(first:)` + `PosterImage(fallbacks:)`, ảnh 404
  nhớ 7 ngày (dấu `.404`); giải mã tối đa 960 điểm ảnh (màn «Chỉ nghe» 1280).
  Giữ ngón tay trên thẻ: Chỉ nghe, mở kênh, theo dõi / bỏ theo dõi, xoá khỏi lịch sử. Cuộn xuống thì thanh trên (tiêu đề, ô tìm, chip)
  trượt khuất, cuộn lên / về đầu thì hiện lại (như menu nổi của Roza).
- **Phát:** bằng trình phát phim của app, luôn qua AVPlayer: danh sách đang xem thành «tập» (video kế / trước, tự sang video sau khi
  hết); chất lượng là «server» (từ 1.27: **mặc định 1080p**, nút chất lượng cạnh nút Menu → hộp chọn 1080p / 720p / 360p / Chỉ nghe, Menu
  ghi «Chất lượng video», hộp ⚙︎ của trang có «Chất lượng video: …»; nhớ theo hồ sơ ở khoá `server_type@video` = `TubeMini.quality`);
  video có quảng cáo đầu thì chờ YouTube mở link
  (`available_in`, vài giây); xem tiếp đúng chỗ và lưu chỗ xem lên máy chủ (15 giây / lần, khi đóng thì lưu ngay) — **theo tài khoản của
  mã (trong nhà không mã = chủ máy chủ), dùng chung với app TubeMini cùng tài khoản, không chia theo người xem, không vào «Lịch sử xem» phim**. «Tải lại» xin link mới. Trên màn xe CarPlay có hình cả khi tắt
  màn iPhone; ô tìm trên bảng điều khiển của điện thoại tìm TubeMini khi đang ở mục này.
- **Người xem:** hồ sơ trẻ em không có mục TubeMini (máy chủ không lọc nội dung trẻ em); giới hạn giờ xem tính cả TubeMini.
- **Thử khi dựng:** bản Mac thử trên Mac mini cùng mạng với máy chủ; trên bản Mac cổng gỡ lỗi `/ui` / `/press` không thấy phần tử — mở
  video bằng `/go?to=play&film=tubemini://video/<id>&ep=tubemini://video/<id>`, đặt địa chỉ bằng `/tube?server=<địa chỉ>` (chờ ping, trả
  ghi chú + địa chỉ đã che mã), `/tube?guide=1` (hộp «Cách lấy mã»), `/tube?bot=1` (như bấm «Chat với bot»). Hộp thoại nằm ở cửa sổ riêng,
  `/shot` không chụp được — chụp cả màn hình Mac (`Mac-Shot`).

## Trang phim hỗ trợ

Có sẵn trong danh sách (menu **Đổi trang phim**). Mở menu này là app đo ngay từng trang: tải trang chủ mất bao lâu,
đọc được bao nhiêu phim, trang nhanh nhất có dấu ★, kèm điểm video các lần xem trước (vd "video mượt").

| Trang | Kiểu giao diện | Cách phát |
| --- | --- | --- |
| yanhh3d.ee | yanhh3d (`flw-item`) | `player.php` → iframe |
| hoathinh3d.ee | HaLim, chia Việt Sub / Thuyết Minh | `player.php` → iframe |
| hhkungfu.ee | HaLim, chia Vietsub / Thuyết Minh | `player.php` → iframe |
| hoathinh3d.pw | HaLimMovies (Phim Lẻ, Đang Chiếu, Lịch Chiếu, Hoàn Thành, Đánh Giá Cao đọc qua API JSON của trang, từ 2.2). Từ 14/11/2026 trang bật lớp chống bot của Cloudflare — xem đoạn «Trang bật chống bot của Cloudflare» dưới bảng (TV 2.18+, Windows 1.16+, Linux 1.2+, iPad / iPhone / Mac 1.18+) | mở thẳng trang tập (trình phát có khoá xác thực riêng) |
| phimmois.fun (trước là phimmoir.fun; từ 06/11/2026 tự chuyển sang phimmoiw.fun — app tự đổi theo) | Next.js kiểu PhimMoi, chia Vietsub / Thuyết Minh / Lồng Tiếng / Song Ngữ | link `.m3u8` → app tự phát (KK Phim, HD); NguonC → iframe |
| mephim.ddns.net (từ 2.5 / iPad 1.5) | ứng dụng React — đọc API JSON `/api/movies/…` của trang (nguồn KKPhim), chia Vietsub / Thuyết Minh | link `.m3u8` → app tự phát (bỏ quảng cáo); trình phát KKPhim → iframe |
| KKPhim — www.kkphim.com (từ 2.6 / iPad 1.6 / Windows 1.3) | không đọc trang: gọi thẳng API công khai `phimapi.com`, chia Vietsub / Thuyết Minh | link `.m3u8` → app tự phát (bỏ quảng cáo); trình phát KKPhim → iframe |
| NguonC — phim.nguonc.com (từ 2.7 / iPad 1.7 / Windows 1.4) | không đọc trang: API công khai `/api/films/…` của NguonC (định dạng riêng) | trình phát NguonC → iframe (app tự bỏ quảng cáo trước phim) |
| VSMOV — vsmov.com (từ 2.7 / iPad 1.7 / Windows 1.4) | không đọc trang: API `/api/…` kiểu KKPhim (khác đường dẫn) | app đọc luồng `.m3u8` trong trang trình phát rồi tự phát (cắt ảnh PNG ngụy trang trước dữ liệu); trình phát VSMOV → iframe |
| CLB Phim Xưa — sc.k-20.xyz (từ 2.7 / iPad 1.7 / Windows 1.4) | add-on Stremio «K20 Phim Tổng Hợp» (`catalog` / `meta` / `stream`), chỉ lấy mục CLB Phim Xưa | tệp MP4 (qua máy chủ trung gian của k-20) → `<video>` |
| Phim Âu Mỹ 4K — dexter.pw (từ 2.19 / iPad · Mac 1.19 / Windows 1.17 / Linux 1.3) | không đọc trang: API JSON `/api/…` của trang (mã phim = mã TMDB), phim bộ chia mùa | luồng HLS fMP4 (`/api/s/<20\|21>/…`) → app tự phát bằng hls.js bản đầy đủ, phụ đề rời OpenSubtitles / Subsource chọn được |

**Tìm kiếm** (từ 1.9.1) tìm cùng lúc trên mọi trang trong danh sách (tối đa 3 trang một lúc, trang đang dùng được hỏi trước),
mỗi trang một nhóm — trang nào trả lời trước thì hiện trước, không chờ trang chậm / không vào được.

mephim.ddns.net (từ 2.5): trang tổng hợp nguồn KKPhim — hoạt hình Trung Quốc, phim bộ / lẻ, TV Shows, thuyết minh / lồng
tiếng; menu cố định + **Thể loại…** / **Quốc gia…**. Máy chủ của trang hay báo lỗi 500 khi nguồn chậm → app gọi thẳng
`phimapi.com` (cùng định dạng, như chính trang web làm); riêng khối Thịnh hành / Song ngữ không có nguồn thay thế.

KKPhim (từ 2.6): trang chủ Hoạt hình Trung Quốc mới cập nhật, Hoạt hình Trung Quốc thuyết minh, Phim mới, Phim bộ / lẻ mới;
menu như mephim thêm «Hoạt hình Trung Quốc thuyết minh» và «Phim chiếu rạp». Nhà mạng chặn tên miền trần `kkphim.com`
(chỉ `www.kkphim.com` vào được): gõ «kkphim.com» khi thêm trang thì app tự hiểu là trang KKPhim có sẵn.

**Server dự phòng KKPhim** (từ 2.6 / iPad 1.6 / Windows 1.3): yanhh3d, hoathinh3d.ee, hhkungfu nhúng chung một trình phát
(streamfree.vip) — hỏng là hỏng cả ba. Mở một tập ở các trang này (và hoathinh3d.pw) thì app tìm cùng phim, cùng số tập
trên KKPhim và thêm **KKPhim Vietsub / Thuyết Minh** vào menu ▼ (luồng HLS, app tự phát, bỏ quảng cáo). Trang chia bản
Vietsub / Thuyết Minh thì chỉ thêm đúng ngôn ngữ đang xem; hoathinh3d.pw có thêm **Trình phát của trang** để quay lại
trình phát gốc. KKPhim được tìm song song với trang tập (chậm / lỗi thì bỏ qua); trang lỗi mà KKPhim có tập thì vẫn xem
được. Tắt / bật: **Cài đặt → Phát video → Server dự phòng KKPhim** (mặc định bật). Lưu ý: bản trên KKPhim có khi dài ngắn
khác bản của trang (vd cắt đoạn đầu), đổi server giữa chừng giữ số giây nên có thể lệch cảnh.

**Trang bật chống bot của Cloudflare** (từ 2.18 / Windows 1.16 / Linux 1.2 / iPad · Mac 1.18): hoathinh3d.pw từ 14/11/2026 trả «Just a moment…» (403,
`cf-mitigated: challenge`) cho mọi trình tải không phải trình duyệt — cả trang, API, ảnh — còn WebView của Android thì bị chặn hẳn
(«Attention Required! … you have been blocked»). App nhận ra lớp chặn, nhớ trang đó 12 giờ và chỉ với trang đó thì đọc bằng trình
duyệt thật; trang bình thường vẫn như cũ. **TV:** gói kèm **GeckoView 141** (engine Firefox, MPL 2.0, `WebFetch.kt`) — phiên Gecko ẩn
mở trang chủ cho trình duyệt tự qua lớp chặn rồi mọi yêu cầu đi qua mạng của Gecko (chung cookie; vẫn theo proxy / Shadowsocks / DNS
mã hoá / vượt chặn qua cổng SOCKS nội bộ riêng); «Trình phát của trang» không mở được trong WebView nên phim phát bằng server KKPhim /
NguonC. APK vì thế ~143 MB (thư viện Gecko cho ARM 32 + 64-bit); Gecko chỉ khởi động khi gặp trang bị chặn (thêm ~200 MB RAM lúc đó).
**Windows:** WebView2 ẩn (`Player/WebFetch.cs`) + `fetch()` trong trang (`app/src/main/assets/web-fetch.js`). **Linux:** WebKitGTK
ẩn trong cửa sổ ngoài màn hình (`linux/app/src/webfetch.rs`, cùng cookie / cổng nội bộ với trình phát) + cùng `web-fetch.js`; lõi Rust
(`web_fetch.rs`) nhận ra lớp chặn và nhờ app đọc hộ (Windows qua sự kiện `web.fetch` của `conbang_core.dll`). **iPad / iPhone /
Mac:** URLSession của Apple hiện chưa bị trang này chặn (đo 14/11/2026: trang, API, ảnh đều 200) — `Core/WebFetch.swift` chỉ chuyển
khi gặp lớp chặn, sang WKWebView ẩn gắn ngoài màn hình (`Player/WebFetcher.swift`, cùng kho cookie / proxy / User-Agent với trình
phát) + cùng `web-fetch.js`; thử ép đường này bằng cổng gỡ lỗi `/web?remember=<tên miền>`. App không giả / không
giải hộ lớp chặn: trang đòi bấm xác nhận, hay chặn hẳn cả engine đang dùng, thì báo «Trang … chặn app này — xem ở nguồn khác».

**Server dự phòng NguonC** (từ 2.7 / iPad 1.7 / Windows 1.4): như KKPhim nhưng tìm trên NguonC (hay có tập mới sớm, vd Mục Thần
Ký tập 108 khi KKPhim chưa có) và thêm **NguonC Vietsub / Thuyết Minh** (trình phát của NguonC, app tự bỏ quảng cáo trước phim).
KKPhim và NguonC tìm song song, nguồn chậm không làm mất nguồn nhanh. Tắt / bật riêng: **Cài đặt → Phát video → Server dự phòng
NguonC**.

NguonC (từ 2.7): ~33 000 phim; trang chủ Hoạt hình mới cập nhật, Phim mới, Phim bộ / lẻ mới, Thuyết minh; menu Hoạt hình, Phim bộ,
Phim lẻ, TV Shows, Thuyết minh, Lồng tiếng, phim theo nước; **Thể loại…** / **Quốc gia…**. VSMOV (từ 2.7): mạnh phim lồng tiếng /
thuyết minh / 4K, ít hoạt hình Trung Quốc; server **HLS** (app tự phát) + **Trình phát VSMOV**. CLB Phim Xưa (từ 2.7, tên miền
`sc.k-20.xyz` của add-on k-20 — app ghi «CLB Phim Xưa»): phim Hồng Kông / TVB / kiếm hiệp cũ, menu theo thể loại / thập niên, mỗi
chất lượng (1080p / 720p / 360p) là một server. Video đi qua máy chủ trung gian của k-20: trên TV mở chậm (~25–35 s), thỉnh thoảng
khựng, tua xa có khi không được (iPad / iPhone / Windows mượt).

**dexter.pw** (từ 2.19 / iPad · iPhone · Mac 1.19 / Windows 1.17 / Linux 1.3, tên trong app «Phim Âu Mỹ 4K (dexter.pw)»): khoảng
6 400 phim lẻ (nhiều phim 4K) + hơn 1 000 phim bộ Âu Mỹ, tên và giới thiệu tiếng Anh; menu Phim mới & nổi bật, Phim bộ, **Thể loại…**,
**Thập niên…**. Mã: `Dexter.kt`, `ios/…/Core/Dexter.swift`, `linux/core/src/dexter.rs` (lõi chung Windows / Linux).

- **Phụ đề** (kho OpenSubtitles / Subsource / Addic7ed của trang, tệp `.vtt` rời): TV ▼ → «Phụ đề», iPad / Mac Menu → «Phụ đề»,
  Windows / Linux bảng điều khiển → «Phụ đề»; «Chữ sớm hơn / Chữ muộn hơn 0,5 s» khi lệch tiếng. Ngôn ngữ, bản và độ lệch nhớ theo người
  xem. Máy chủ của trang tải phụ đề lúc có người hỏi: tệp có khi 404 «No such subtitle» / treo lúc đầu, danh sách phim bộ báo
  `pending` vài phút → `hls.html` tự thử tệp sau (20 s mỗi tệp), hết tiếng Việt thì tạm dùng tiếng Anh (có báo) và thử lại 3 lần cách
  45 s; TV hỏi lại danh sách mỗi 4 s tới 3 phút.
- **Chất lượng** (TV, Windows, Linux): Tự động / 4K / 1080p / 720p / 480p — chỉ hiện bản phim có; bản 4K khung rộng (3840×1600) tính là
  4K. Tự động = `capLevelToPlayerSize` + `capLevelOnFPSDrop` của hls.js (máy yếu tự hạ). iPad / iPhone / Mac không có nút này: WKWebView
  không có MediaSource nên WebKit tự phát HLS và tự chọn.
- **Mùa:** hết mùa tự sang mùa sau, nút «Xem từ / Mới nhất» ghi mùa, mùa 0 thành «Tập đặc biệt».
- Máy chủ 20 của phim bộ tách âm thanh riêng (AUDIO rendition) → cần hls.js **bản đầy đủ** (`app/src/main/assets/hls.min.js`, 1.5.20,
  khớp gói npm); các trang khác vẫn dùng bản nhẹ. Bản máy tính phát dexter.pw bằng trang HLS trong WebView (để có phụ đề), chưa qua mpv.
- Trang `hls.html` dùng chung cho cả năm nền tảng có thêm tham số `{{SUBS}}` `{{SUBI}}` `{{SUBD}}` `{{FILE}}` `{{HLSJS}}` `{{CAP}}` —
  thêm tham số mới thì phải điền ở **mọi** nền tảng, thiếu là mọi luồng HLS của nền tảng đó hỏng.

App không viết riêng cho từng trang mà nhận dạng theo mẫu giao diện, nên trang khác cùng kiểu (yanhh3d / theme HaLim /
Next.js kiểu PhimMoi) thường cũng chạy: **Đổi trang phim** → **＋ Thêm trang khác…** rồi gõ tên miền (từ 2.1), hoặc nhập
tên miền trong **Cài đặt** → **Lưu** → **Kiểm tra kết nối**. Trang mẫu đã xoá thì thêm lại bằng **＋ Thêm lại: …** ở cuối
danh sách (iPad: mục "Thêm trang"; vuốt trái một trang để xoá). Trang nào không có `player.php` thì app tự mở trang tập
và phóng trình phát ra toàn màn hình.

**Thêm nhiều trang một lần** (TV 2.22 / iPad · iPhone · Mac 1.22 / Windows 1.20 / Linux 1.6): ô thêm trang nhận nhiều dòng — dán
danh sách tên miền, mỗi dòng (hoặc mỗi chữ cách nhau) một trang. TV: **Cài đặt** → **Danh sách trang phim** → **＋ Thêm nhiều
trang…** (hoặc **Đổi trang phim** → **＋ Thêm trang khác…**, Enter = xuống dòng); iPad / iPhone / Mac: **Chọn trang phim** → ô
«Thêm trang» hoặc **Cài đặt** → **Địa chỉ trang phim** → **Lưu**; Windows / Linux: **Đổi trang phim** → ô «Thêm trang» (Ctrl+Enter
= Thêm). App bỏ dòng trống, dòng `#`, chữ không có dấu chấm và số bản kiểu `1.5`; bỏ ký tự bao quanh (`" ' < > , ; ( ) [ ]`, dấu
chấm cuối câu); rút mỗi trang về gốc `scheme://tên-miền[:cổng]`; trang đã có (không tính `www.`, http / https, dấu `/` cuối, đường
dẫn — có tính cổng) tự bỏ qua. Dán nhiều trang thì chỉ thêm vào cuối danh sách (đồng bộ trong nhà ghi nhận), **không đổi trang đang
dùng**, báo «Đã thêm N trang: a, b, c (bỏ qua K đã có)»; một trang thì như trước. iPad / iPhone (từ 1.22.1): chọn ô là danh sách
tự cuộn ô lên sát thanh tiêu đề để bàn phím không che (`TextEditor` trong List / Form không tự cuộn như ô một dòng). Cùng một luật ở năm bản: `SitePaste.kt` (TV),
`Prefs.parseSites` (Swift), `prefs::split_sites` / `add_sites` (lõi Rust, bản Linux) và `Prefs.SplitSites` / `AddSites` (Windows).

phimmois.fun là trang tổng hợp: ngoài hoạt hình 3D (khối "Hoạt hình Trung Quốc mới cập nhật" đầu trang chủ) còn phim
bộ / phim lẻ Hàn, Trung, Âu Mỹ, Nhật, Thái. Menu có Hoạt hình, Phim bộ mới, Phim lẻ mới, 5 mục theo nước, 10 thể
loại trên menu của trang, và **Thể loại…** / **Quốc gia…** (từ 1.9.1) để chọn trong đủ danh sách của bộ lọc. Server: **KK Phim** (nhanh nhất), **NguonC**
(app tự bỏ qua quảng cáo trước phim), **HD** (bản Song Ngữ, có phụ đề tiếng Việt), OPhim (đang hỏng).

## Cài lên tivi

- Tải `MTV-<phiên bản>.apk` ở [Releases](https://github.com/maptoan/MTV/releases/latest) (hoặc thẳng
  [`MTV.apk`](https://github.com/maptoan/MTV/releases/latest/download/MTV.apk) — luôn là bản mới nhất),
  chép vào USB / dùng app "Send Files to TV" rồi mở bằng trình quản lý file trên tivi.
- Qua mạng (tivi/box bật gỡ lỗi ADB): `.\build.ps1 -Install <IP-tivi>` (dựng từ mã nguồn rồi cài).
- Đã có bản 1.3 trở lên thì không cần cài tay nữa: app tự tìm bản mới và hỏi cài.

<a id="downloader"></a>

## Cài trên Android TV bằng Downloader

Cách nhanh nhất để cài MTV lên tivi / box Android — không cần USB hay máy tính:

1. Trên tivi, mở **CH Play** và cài app **Downloader** (của AFTVnews).
2. Mở Downloader, nhập mã **`1806154`** rồi bấm **Go**.
3. Tải xong chọn **Install**. Lần đầu tivi hỏi cho phép Downloader cài ứng dụng thì cho phép.

Cài xong, các bản sau app tự cập nhật.

**Mời bạn bè (từ 2.16):** trong app, menu bên trái → **Mời bạn bè cài app** (hoặc Cài đặt → Liên hệ) hiện mã này thật to kèm mã QR
mở đúng mục hướng dẫn này — khách chụp bằng điện thoại là có đủ cách cài mang về. Bản iPad / iPhone (từ 1.16) và bản Windows
(từ 1.14) cũng có: Cài đặt → **Cài lên tivi / mời bạn bè** — mã to, ba bước, nút gửi / chép sẵn tin nhắn hướng dẫn.

- Trên trình duyệt: `aftv.news/1806154` (tải cùng tệp; trang thông tin của mã: `aftv.news/1806154+`).
- **Link cố định:** `https://github.com/maptoan/MTV/releases/latest/download/MTV.apk`

Link này luôn tải thẳng APK của bản TV mới nhất — `MTV.apk` là bản sao giống hệt `MTV-<phiên bản>.apk`. Link đi theo release đang được đánh dấu **Latest** nên bản TV luôn là
Latest, bản Windows / iPad thì không — xem [Phát hành bản mới](#phát-hành-bản-mới-app-tự-cập-nhật). GitHub đôi lúc lỗi tải tệp (đã gặp
11/2026): thử lại sau, hoặc cài theo mục trên.

## Bản iPad

Cùng app cho iPad và iPhone (iOS / iPadOS 15 trở lên, cài bằng TrollStore; iPhone từ 1.3), viết riêng bằng Swift (thư mục
`ios/`), đủ các tính năng chính của bản TV, điều khiển bằng chạm:

- **Cài:** cần TrollStore. Tải bản mới nhất qua (sau khi phát hành — hiện chưa có release iOS nào)
  [link cố định](https://github.com/maptoan/MTV/releases/download/mtv_ios/MTV-iPad.ipa) (hoặc
  `MTV-iPad-<bản>.ipa` ở release `ios-v<bản>`; một tệp cho cả iPad và iPhone) → mở bằng TrollStore → Install. Bản sau app tự tìm trên GitHub (release `ios-v…`) và mở TrollStore để cài đè, giữ lịch sử xem:
  hộp thoại «Có bản mới» → **Cài đặt ngay** → TrollStore tự tải rồi hỏi Install (cả iOS / iPadOS 15 từ 1.8.2; bản 1.8.1 trở
  về trước trên iOS 15 bấm «Kiểm tra cập nhật» trong Cài đặt không hiện hộp thoại — tải tay một lần lên 1.8.2).
- **iPhone** (từ 1.3): màn chính dọc hoặc ngang (menu ẩn vào nút ☰), trình phát luôn xem ngang, thanh nút gọn (chạm đúp hai
  bên để lùi / tới 10 giây).
- **Widget «Xem tiếp»** (từ 1.3): giữ ngón tay trên màn hình chính → **＋** → MTV; cỡ nhỏ / vừa / lớn = 1 / 3 / 6
  phim đang xem dở của người xem đang dùng; chạm một phim là mở app phát tiếp đúng chỗ.
- **Cỡ chữ** (từ 1.3): Cài đặt → Cỡ chữ (Nhỏ / Vừa / Lớn / Rất lớn / Cực lớn), dùng chung cả máy.
- **Màn chính:** menu bên trái (iPad dọc / chia đôi màn hình thì ẩn vào nút ☰), lưới phim, hàng **Có tập mới** và
  **Xem tiếp** (chạm là phát tiếp; giữ ngón tay để xoá khỏi lịch sử / bỏ theo dõi), tìm cùng lúc mọi trang, Đổi trang
  phim (đo tốc độ), Duyệt web, Cài đặt.
- **Xem phim:** chạm vào phim để hiện / ẩn thanh nút (Thoát, tập trước / sau, lùi / tới 10 giây, dừng / phát, Menu) và
  thanh thời gian kéo để tua; chạm đúp nửa trái / phải: lùi / tới 10 giây. Menu: đổi server (kèm điểm), đổi bản, nhạc mở
  đầu, tốc độ, khung hình, hẹn giờ tắt, mở trang web của tập; **Danh sách tập** mở trang phim, cuộn tới tập đang xem.
- **Bàn phím rời:** Space / K dừng–phát, ◀ ▶ (J / L) tua (giữ để tua nhanh), ▲ hiện thanh, ▼ / M menu, N / P tập
  sau / trước, số 0–9 nhảy tới 0–90%, F vừa / lấp đầy, S tốc độ, W thu nhỏ, Esc / ⌘W thoát; trong Duyệt web Esc = lùi trang.
  Từ 1.3 ở màn chính: mũi tên chọn phim, Enter / Space mở, Delete xoá khỏi lịch sử, ⌘F tìm, ⌘1 / ⌘2 / ⌘3 Trang chủ /
  Lịch sử / Theo dõi, ⌥▲ ▼ mục menu trước / sau, ⌘R tải lại, ⌘O đổi trang phim, ⌘E đổi người xem, ⌘, Cài đặt; trang phim:
  mũi tên chọn tập, Enter phát, [ ] đổi bản phim, ⌘D theo dõi, Esc / ⌘[ quay lại; gõ mã PIN bằng phím số. Giữ ⌘ để xem
  bảng phím tắt.
- **Chuột / bàn di chuột** (từ 1.3): rê chuột trên phim thì hiện thanh nút (đứng yên thì ẩn con trỏ), cuộn ngang để tua,
  cuộn dọc chỉnh âm lượng, chụm hai ngón vừa / lấp đầy; ô phim / nút sáng lên khi rê chuột.
- **Cử chỉ lúc xem** (từ 1.2): vuốt ngang để tua (giữa màn hình hiện giờ tới và quãng tua; cả bề ngang = 2 phút),
  vuốt dọc nửa trái chỉnh độ sáng / nửa phải chỉnh âm lượng, giữ tay xem nhanh 2× tới khi nhấc tay, chụm / mở hai
  ngón: vừa / lấp đầy màn hình. Vuốt bắt đầu sát mép trên / dưới vẫn để cho iPad; rời trình phát thì độ sáng trở lại.
- **Màn hình khoá, Trung tâm điều khiển, AirPods** (từ 1.2): tên phim, tập, ảnh phim; phát / dừng, tua, kéo thanh thời
  gian, tập trước / sau (AirPods chạm hai lần: tập sau).
- **Proxy SOCKS5 / Shadowsocks, Vượt chặn nhà mạng, Giới hạn giờ xem** (từ 1.2; Shadowsocks từ 1.13): như bản TV — xem [Proxy](#proxy-socks5--shadowsocks),
  [Vượt chặn nhà mạng](#vượt-chặn-nhà-mạng-từ-21), [Giới hạn giờ xem](#giới-hạn-giờ-xem-từ-21).
- **Người xem / hình trong hình** (từ 1.1, như bản TV 2.0 — xem [Người xem](#người-xem-từ-20) và
  [Thu nhỏ phim](#thu-nhỏ-phim--hình-trong-hình-từ-20)): mở app chọn "Ai đang xem?", mã PIN gõ trên bàn phím số của màn
  hình; nút thu nhỏ cạnh nút Menu của trình phát → phim chạy tiếp ở cửa sổ nổi của iPad (cửa sổ có nút phóng to / đóng);
  vuốt về màn hình chính lúc đang xem là tự thu nhỏ (Cài đặt → Phát video).
- **DNS mã hoá** (từ 1.11, bật sẵn): như bản TV — xem [DNS mã hoá](#dns-mã-hoá-doh--dot-bật-sẵn-từ-211).
- **Cài lên tivi / mời bạn bè** (từ 1.16): Cài đặt → Liên hệ → «Cài lên tivi / mời bạn bè — mã Downloader 1806154» hiện mã
  Downloader thật to và ba bước cài bản TV; «Gửi hướng dẫn…» mở bảng chia sẻ của máy (Zalo, Tin nhắn, AirDrop…) với sẵn tin nhắn
  hướng dẫn, «Chép» chép tin nhắn đó — xem [Cài trên Android TV bằng Downloader](#cài-trên-android-tv-bằng-downloader).
- **Khác bản TV:** không có con trỏ ảo (chạm thẳng vào trang web). Lúc bật proxy / vượt chặn / DNS mã hoá, trên iPadOS 15–16
  app không giữ cookie của trang web sau khi tắt app.

### Màn xe CarPlay (iPhone, từ 1.24)

Apple chỉ cho app lên CarPlay bằng giao diện mẫu và không cho phát video; app cài bằng TrollStore nên tự khai quyền `SBStarkCapable`
(`ios/scripts/package.sh`) và cảnh `UIWindowSceneSessionRoleCarPlay` (khoá `UIApplicationSceneManifest~iphone` trong `ios/project.yml` —
iPad / Mac giữ một cửa sổ) — cách của [CarTube](https://github.com/Avangelista/CarTube). Mã: `ios/ConBangTV/Sources/UI/CarScreen.swift`,
`UI/CarInput.m`, `Player/NativeFilm.swift`.

- **Dùng:** cắm iPhone vào xe / màn CarPlay (màn cảm ứng) → chạm biểu tượng MTV trên CarPlay. Màn xe hiện **nguyên giao diện app**
  (chạm trên màn xe); điện thoại thành **bảng điều khiển**: phim / kênh đang phát và nút điều khiển, ô tìm phim (kết quả hiện trên màn
  xe), «Tắt sáng màn điện thoại», «Dùng trên điện thoại» (giao diện về điện thoại; đang xem thì phim đóng ở màn xe và mở lại đúng chỗ ở
  điện thoại — và ngược lại). Rút dây thì phim đóng (lưu chỗ xem), không tự phát tiếp trên điện thoại.
- **Phim trên màn xe:** luồng `.m3u8` / tệp video (KKPhim…) phát bằng **AVPlayer** — có hình cả khi tắt màn iPhone, tự bỏ khối quảng
  cáo KKPhim chèn giữa phim; danh sách phát và đoạn video đi qua mạng của app (DNS mã hoá / vượt chặn / proxy — cổng chuyển tiếp
  127.0.0.1). Server riêng của trang (nhúng, mã hoá) chỉ phát được bằng trình phát web: WebKit bỏ khung hình khi màn iPhone tắt nên
  cần màn iPhone bật (bấm «Tắt sáng màn điện thoại» cho tối hẳn); vì vậy trên màn xe app tự mở server KKPhim dự phòng (cùng kiểu
  Vietsub / Thuyết minh) nếu phim có. AVPlayer không mở được luồng thì tự quay về trình phát web. Truyền hình (AVPlayer) có hình cả khi
  tắt màn iPhone.
- **Xe đang chạy** (tốc độ GPS ≥ 10 km/h trong 2 giây; dừng: < 4 km/h trong 6 giây): màn xe bị che, chỉ phát tiếng, nút điều khiển cỡ
  lớn. Lần đầu nối xe iPhone hỏi quyền vị trí — chọn «Cho phép khi dùng ứng dụng».
- **Gõ chữ trên màn xe:** bàn phím riêng của app (bàn phím của iPhone hiện trên màn xe bị lỗi).
- **Thử khi không có người ngồi cạnh** (iPhone thử có jailbreak Dopamine): cổng gỡ lỗi `/car` (trạng thái; `phone=1|0`, `moving=1|0|auto`,
  `type=…`), thêm `w=phone|car` cho `/shot` `/ui` `/press`…; công cụ mở khoá / chạm biểu tượng CarPlay nằm ngoài repo (bộ công cụ máy thử).

## Bản Mac

Chính app iPad dựng thành app Mac bằng **Mac Catalyst** (cùng mã nguồn `ios/`, cùng số bản với bản iPad): macOS 12 trở lên,
máy Intel và máy chip Apple (M1…), giao diện và tính năng như bản iPad, dùng chuột / bàn di chuột / bàn phím (phím tắt như
mục «Bàn phím rời» của [Bản iPad](#bản-ipad)).

- **Cài:** tải bản mới nhất qua (sau khi có bản Mac đầu tiên) [link cố định](https://github.com/maptoan/MTV/releases/download/mtv_macos/MTV-Mac.zip)
  (hoặc `MTV-Mac-<bản>.zip` ở release `mac-v<bản>`), mở tệp .zip, kéo **MTV** vào thư mục
  **Applications** (Ứng dụng) rồi mở. App không mua chứng chỉ của Apple (ký ad-hoc) nên lần đầu macOS chặn — mở hộp thoại:
  «Không thể mở "MTV" vì ứng dụng này đến từ một nhà phát triển chưa được xác định» → **OK** → **Cài đặt hệ thống → Quyền riêng tư & Bảo mật**, kéo xuống mục Bảo mật → «"MTV" đã bị chặn…» → **Vẫn mở** → nhập mật khẩu máy → **Mở**. Chỉ làm một lần; các bản sau app tự cập
  nhật. Hoặc trong Terminal: `xattr -dr com.apple.quarantine /Applications/MTV.app`.
- **Tự cập nhật:** app tìm bản mới (release `mac-v…`, tệp `.zip`) như bản iPad; bấm **Cài đặt ngay** thì app tự tải, kiểm
  (đúng mã gói, đúng số bản, chữ ký còn nguyên), thay chính nó rồi mở lại — không hỏi Gatekeeper nữa. Chỉ tự thay được khi app
  nằm ở chỗ ghi được (Applications); chạy thẳng từ Downloads thì macOS chạy bản sao tạm chỉ đọc → app báo và mở link tải.
- **Khác bản iPad:** không có widget, không cần TrollStore; mật khẩu proxy cất trong tệp riêng của tài khoản macOS
  (`~/Library/Application Support/vn.mtv.tv/secret.json`, quyền 0600) thay cho Keychain — app ký ad-hoc không dùng
  được Keychain kiểu iOS, còn Keychain kiểu cũ hỏi lại mật khẩu máy sau mỗi lần app tự cập nhật. Cửa sổ nhỏ nhất 900 × 600.
- **Dựng:** CI (`.github/workflows/mac.yml`) dựng Intel + Apple Silicon, `ios/scripts/package-mac.sh` ký ad-hoc và
  nén `.zip` (artifact `MTV-Mac-<bản>-zip`); trên Mac trong nhà: `.\ios\scripts\mac-build.ps1 -Mac [-Release] [-Run]`. Phát hành:
  tự động khi đẩy tag `mac-v…` (không bao giờ là Latest); dựng tay bằng `.\release.ps1 mac -Notes <ghi chú> -File MTV-Mac-<bản>.zip` vẫn được (dự phòng khi CI lỗi).
- Biểu tượng: `node design/render.mjs mac c` (các cỡ macOS 16–1024, bo góc theo lưới icon của macOS, cùng bộ AppIcon).

## Bản Windows

App cho máy tính và mini PC cắm tivi chạy Windows 10 / 11 (thư mục `windows/`, C# .NET 8 + WPF + WebView2; từ 1.16 phần lõi —
đọc trang, trang chủ tổng hợp, cài đặt, mạng, đồng bộ — là **lõi Rust dùng chung với bản Linux** `linux/core`, gói thành
`conbang_core.dll` qua `linux/ffi`; giao diện WPF giữ nguyên), dùng được cả chuột lẫn bàn phím / remote:

- **Cài:** tải bản mới nhất qua
  [link cố định](https://github.com/maptoan/MTV/releases/download/mtv_windows/MTV-Windows.exe) (hoặc
  `MTV-Windows-<bản>.exe` ở release `win-v<bản>`), để vào thư mục nào cũng được rồi mở — không cần cài .NET. Lần đầu Windows báo «Windows protected your PC» (app chưa có chữ ký số): **More info → Run anyway**. Cần Microsoft
  Edge WebView2 Runtime (Windows 10 / 11 cập nhật thường có sẵn; máy chưa có thì app báo và mở trang tải). Dữ liệu ở
  `%LOCALAPPDATA%\MTV`. Bản sau tự cập nhật (Cài đặt → **Kiểm tra cập nhật**; tự hỏi tối đa 2 giờ một lần). Từ 1.16 tệp
  khoảng 114 MB vì kèm trình phát mpv.
- **Trình phát native (từ 1.16; Cài đặt → «Trình phát (thử nghiệm)»: Native (mpv) / Web (WebView2), mặc định Native):** luồng
  `.m3u8` / tệp video trực tiếp (KKPhim, VSMOV, CLB Phim Xưa, server dự phòng KKPhim…) phát bằng **libmpv** vẽ thẳng vào cửa sổ app
  (Direct3D 11, giải mã bằng card — `hwdec=auto-safe`), tải qua cổng phát nội bộ của lõi như bản Linux (bỏ quảng cáo, DNS mã
  hoá, vượt chặn, proxy). Trình phát nhúng của trang (JW Player) thì app thử lấy link luồng rồi chuyển sang mpv; luồng có mã hoá
  riêng (yanhh3d / streamfree, NguonC) vẫn phát bằng trang. mpv lỗi / 20 giây chưa chạy → tự quay về trình phát web, đúng chỗ đang
  xem. Đo khi xem phim KK 1080p: 1 tiến trình, ~520 MB, CPU ~0,3% một nhân (WebView2: 8 tiến trình, ~920 MB, 1,3–1,9%). Cửa sổ
  phim nhỏ, toàn màn hình, tốc độ, đổi bản / tập / server như cũ.
  **Giấy phép:** `libmpv-2.dll` là bản dựng LGPL của [zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild) (tag
  `2026-11-12-fe753a7824`, `windows/build.ps1` tải đúng SHA-256) từ [mpv](https://github.com/mpv-player/mpv) — LGPL 2.1 trở lên;
  mã nguồn mpv / FFmpeg ở các link đó.
- **Trang bật lớp chống bot của Cloudflare** (từ 1.16 — hoathinh3d.pw từ 14/11/2026 trả «Just a moment…» / 403 cho mọi trình tải
  không phải trình duyệt, cả trang, API lẫn ảnh): lõi nhận ra lớp chặn (`cf-mitigated: challenge`) và nhờ app đọc hộ bằng một
  **WebView2 ẩn** (`Player/WebFetch.cs`, cùng cookie với trình phát): mở trang chủ cho trình duyệt tự qua lớp chặn (~0,4–1 giây),
  rồi mỗi yêu cầu là `fetch()` ngay trong trang đó (`app/src/main/assets/web-fetch.js`); ảnh bìa cũng qua đây. Nhớ trang bị chặn
  12 giờ; 5 phút không dùng thì đóng WebView ẩn. App không giả / không giải hộ lớp chặn — trang đòi bấm xác nhận thì báo lỗi.
- **Màn chính:** menu bên trái (Người xem, Trang chủ, Tìm kiếm, Xem tiếp / Lịch sử, Theo dõi, các mục của trang, Thể loại… /
  Quốc gia…, Đổi trang phim, Đồng bộ trong nhà, Cài đặt), lưới phim; chi tiết phim có Xem tiếp, Xem từ đầu, Mới nhất, Theo dõi, các bản
  (Vietsub / Thuyết Minh) và danh sách tập (tập đã xem màu xanh).
- **Phím:** mũi tên đi theo vị trí trên màn (như remote TV), Enter chọn, Esc / Backspace / phím Back của remote quay lại,
  F11 (Alt+Enter) toàn màn hình (đang toàn màn hình thì menu có «⤡ Thoát toàn màn hình», Esc ở menu cũng thoát — từ 1.4),
  Ctrl+F tìm kiếm. Xem phim: Space / Enter / K phát – dừng, ◀ ▶ (J / L) tua (giữ phím tua
  nhanh dần), ▲ thời gian, ▼ / M / phím Menu mở bảng (server, bản, tập, tốc độ, khung hình, nhạc mở đầu, tải lại, bấm
  thẳng vào trang, mở trang tập trên trình duyệt), N / P (PageDown / PageUp, phím tập sau / trước) đổi tập, 0–9 nhảy
  0–90%, F toàn màn hình, W thu nhỏ phim, Esc thoát phim.
- **Chuột:** rê để hiện thanh điều khiển, bấm vào phim phát / dừng, bấm đúp toàn màn hình, bấm thanh tua nhảy tới chỗ đó,
  Delete hoặc chuột phải trên thẻ phim (Lịch sử / Theo dõi) để xoá; nút lùi của chuột = quay lại.
- **Cài đặt:** bước tua, tự chuyển tập, **cỡ giao diện** 100–175% (ngồi xa tivi), mở app ở toàn màn hình, **vượt chặn nhà
  mạng** mức 1 / 2, **proxy SOCKS5** (từ 1.2) / **Shadowsocks** (từ 1.10), **server dự phòng KKPhim** (từ 1.3) / **NguonC** (từ 1.4), tự kiểm tra bản mới, xoá lịch sử / dữ
  liệu duyệt web.
- **Người xem** (từ 1.2, như TV 2.0): menu «👤 Người xem» → «Ai đang xem?» / «Quản lý người xem…»: tối đa 8 người, mỗi người
  một lịch sử / Xem tiếp / theo dõi / trang phim / server / cách xem; khoá bằng mã PIN 4 số; hỏi khi mở app (từ 2 người) và
  khi rời app hơn 30 phút; người đang dùng có khoá thì nền đen kín tới khi nhập đúng mã. **Giới hạn giờ xem** + mã PIN phụ
  huynh như TV 2.1 (cùng khoá, cùng cách đếm).
- **Cửa sổ phim nhỏ** (từ 1.2): nút «▣ Thu nhỏ» / phím W / thu nhỏ cửa sổ app lúc đang xem (Cài đặt bật / tắt) → phim chạy tiếp
  ở cửa sổ nhỏ luôn nổi trên cùng, góc dưới phải (kéo thanh dưới để dời, kéo góc để đổi cỡ, bấm đúp / ⤢ để phóng to); menu có
  «Phóng to phim đang xem» / «Tắt phim thu nhỏ».
- **Đồng bộ trong nhà** (từ 1.2): menu «⇄ Đồng bộ trong nhà» — như mục [Đồng bộ trong nhà](#đồng-bộ-trong-nhà-từ-22): hiện mã
  ghép của máy tính, tìm máy trong mạng, ghép bằng mã hoặc IP của máy kia. Lần đầu Windows hỏi cho dùng mạng: **Cho phép** (mạng
  riêng) — không thì TV / iPad không gọi sang máy tính được (máy tính vẫn tự gọi sang TV / iPad). Từ 1.16 máy tính **tự đồng bộ 3
  phút một lần** khi app đang mở (trừ lúc thu nhỏ / đang xem phim; mở lại cửa sổ hay thoát phim là đồng bộ ngay) — mỗi lần đồng bộ
  là hai chiều, nên không cho phép (hoặc Windows không hỏi) thì thay đổi trên TV vẫn sang máy tính chậm nhất 3 phút; nên ghép từ
  phía máy tính (gõ mã đang hiện trên TV).
- **DNS mã hoá** (từ 1.8, bật sẵn): như bản TV — xem [DNS mã hoá](#dns-mã-hoá-doh--dot-bật-sẵn-từ-211).
- **Cài lên tivi / mời bạn bè** (từ 1.14): Cài đặt → Giới thiệu → «Cài lên tivi / mời bạn bè — mã Downloader 1806154» hiện mã
  Downloader thật to và ba bước cài bản TV; nút «Chép hướng dẫn để gửi bạn bè» (dán vào Zalo, tin nhắn), «Chép mã», «Mở trang
  hướng dẫn» — xem [Cài trên Android TV bằng Downloader](#cài-trên-android-tv-bằng-downloader).
- **Chưa có:** xem riêng, chấm điểm server.

## Bản Linux

App cho máy tính / mini PC chạy **Ubuntu 22.04+, Linux Mint 21+, Debian 12+** (64-bit x86; thư mục `linux/`, Rust + GTK3 +
WebKitGTK 4.1), dùng được cả chuột lẫn bàn phím / remote — giao diện, phím và tính năng như [Bản Windows](#bản-windows):

- **Cài:** tải tệp `.deb` rồi mở bằng App Center / «Software Install», hoặc `sudo apt install ./MTV-Linux-<bản>.deb` (apt tự
  cài GTK / WebKitGTK / GStreamer còn thiếu, và libmpv — gói gợi ý từ 1.1). App hiện trong danh sách ứng dụng với tên «MTV». Tệp `.deb` chỉ vài MB vì
  dùng thư viện có sẵn của hệ thống. Dữ liệu ở `~/.local/share/mtv` (mật khẩu proxy / khoá Shadowsocks trong
  `secret.json`, quyền 600 — không dùng kho khoá GNOME vì máy tự đăng nhập thì kho khoá bị khoá), ảnh bìa ở
  `~/.cache/mtv/img`.
- **Trình phát:** WebKitGTK dùng chung trang phát của bản Android (`player.html` / `hls.html` / `player-agent.js`); trang bọc
  nạp tại địa chỉ trang tập (`load_alternate_html`), hls.js gắn thẳng vào trang. Mọi kết nối của app và trình phát đi qua cổng
  SOCKS5 nội bộ 127.0.0.1 (DNS mã hoá, vượt chặn, proxy) — tên miền quảng cáo / theo dõi bị từ chối ngay ở cổng này. JW Player
  (streamfree.vip) trên WebKitGTK không tự phát → app tự gửi lệnh phát sau 2,5 giây. Giải mã H.264 bằng GStreamer
  (`gstreamer1.0-libav`); máy có card Intel / AMD cài thêm `gstreamer1.0-vaapi` để giải mã bằng phần cứng.
- **Trình phát native (từ 1.1, thử nghiệm; Cài đặt → «Trình phát (thử nghiệm)»: Native / Web, mặc định Native):** luồng `.m3u8` /
  tệp video trực tiếp (KKPhim, mephim, server KK của phimmois, server dự phòng KKPhim, VSMOV, CLB Phim Xưa) phát bằng **libmpv**
  (`app/src/mpv.rs` nạp lúc chạy `libmpv.so.2` / `.so.1` — không cần lúc dựng; `app/src/native.rs` vẽ bằng render API phần mềm vào
  bộ nhớ rồi cairo dán lên; máy có card đồ hoạ giải mã bằng card rồi chép về — `hwdec=auto-copy-safe`; `CONBANG_NATIVE_RENDER=gl`
  thì vẽ bằng OpenGL, chưa thử trên máy thật). Mpv chỉ tải từ **cổng phát nội bộ** (`core/src/media_proxy.rs`, 127.0.0.1, mã phiên
  ngẫu nhiên, đường dẫn chỉ mang số thứ tự): cổng tải hộ qua máy khách của app (DNS mã hoá, vượt chặn, proxy), bỏ khối quảng cáo như
  `hls.html`, bỏ phần ngụy trang PNG (VSMOV), bỏ phần trước `WEBVTT` của phụ đề rời, nối các khúc 206 ngắn (CLB Phim Xưa trả 8 MB mỗi
  lần) thành một luồng liền. Trạng thái / lệnh theo đúng giao thức của `player-agent.js` nên mọi logic của trình phát giữ nguyên;
  khung hình là `gtk::Stack` (WebView | mpv) mà cửa sổ phim nhỏ mang đi. Trình phát nhúng (JW Player): app đọc link luồng, kiểm trước
  trong lúc trang vẫn mở — streamfree (SAMPLE-AES, `KEYFORMAT` riêng, khoá gói kín) và NguonC / streamc (cả danh sách mã hoá
  `#ENC-AESGCM`) **không phát native** (không vượt lớp bảo vệ nội dung), trình phát của trang chạy tiếp. Mpv lỗi lúc mở / lỗi giữa
  chừng / quá 20 giây chưa chạy → tự phát lại server đó bằng WebView, đúng chỗ đang xem. Đo trên máy ảo (không card đồ hoạ, KKPhim
  2542×1080 toàn màn hình): WebView 120% CPU · 490 MB riêng, mpv 87% CPU · 333 MB. Thoát phim: huỷ mpv và tắt tiến trình WebKit
  của trình phát (`webkit_web_view_terminate_web_process`, tra lúc chạy) — trả 200–300 MB.
- **Tự cập nhật:** Cài đặt → **Kiểm tra cập nhật** (tự hỏi tối đa 2 giờ một lần) — tải `.deb` của release `linux-v<bản>`, kiểm tên
  gói / số bản / kiến trúc, cài bằng `pkexec apt-get install` (hệ thống hỏi mật khẩu máy) rồi mở lại app.
- **Đồng bộ trong nhà:** như TV / iPad / Windows (cổng 8791, mDNS `_conbangtv._tcp`, nền tảng «linux»).
- **Cửa sổ phim nhỏ:** nút «▣ Thu nhỏ» / phím W — phim chạy tiếp ở cửa sổ nhỏ, cửa sổ app trở lại các trang (bấm vào phim:
  phát / dừng, bấm đúp hoặc Enter: phóng to, Esc: tắt). Trên X11 cửa sổ nhỏ luôn nổi ở góc dưới phải; GNOME Wayland không cho app
  tự đặt chỗ / tự nổi trên cùng — muốn thì Alt+Space → «Luôn ở trên».
- **Font chữ:** Inter (gần giống San Francisco của iOS nhất trong các font mở, đủ dấu tiếng Việt; tiêu đề lớn dùng Inter Display) —
  nhúng sẵn trong app, giấy phép SIL OFL ở `/usr/share/doc/mtv/Inter-OFL.txt`.
- **Máy không có card đồ hoạ** (máy ảo…): app tự tắt dựng hình bằng OpenGL giả lập của WebKit (đo trên máy ảo: phim 1080p từ 240%
  còn 72% CPU, không rơi khung). Ép bằng biến môi trường `CONBANG_HWACCEL=never|always|ondemand`.
- **Chưa có:** xem riêng, chấm điểm server.

Dựng: CI (`.github/workflows/linux.yml`) dựng trên `ubuntu-22.04`, chạy `cargo test -p conbang-core`, đóng gói `.deb`
(artifact `MTV-Linux-<bản>-deb`); phát hành tự động khi đẩy tag `linux-v…` (không bao giờ là Latest). Dựng tay:
`.\linux\build.ps1 [-CoreOnly] [-Test] [-Run]` gửi mã nguồn sang máy Ubuntu thử (bộ lệnh `E:\DEV_CODE\_May_Test_App\ubuntu.ps1`),
dựng và chạy test / mở app trên màn hình máy đó (bản thử có cổng gỡ lỗi 127.0.0.1:8790 khi chạy với `CONBANG_DEBUG=1`; thử đường
tự chuyển của trình phát native: `/native?fail=1` giả mpv lỗi, `/native?hang=1|0` giả cổng phát treo).
Bản phát hành dựng tay: `bash linux/packaging/release-build.sh <thư mục ra>` trên máy Ubuntu — dựng trong container Ubuntu 22.04 (podman,
glibc 2.35) rồi đóng gói `.deb` (`linux/packaging/make-deb.sh`). Mã NextDNS lấy từ `keys/nextdns.txt` lúc dựng (`linux/core/build.rs`).

## Phím điều khiển

| Màn hình | Phím |
| --- | --- |
| Ai đang xem? (nhà có từ 2 người xem) | ◀ ▶: chọn người • OK: vào (người có 🔒: gõ mã PIN bằng phím số / bàn phím ảo) • **Sửa người xem…**: mở Cài đặt • Back: xem tiếp bằng người đang dùng (người đó có PIN thì thoát app) |
| Trang chủ / danh sách | Mũi tên: di chuyển • OK/Enter: mở phim (hàng **Xem tiếp**: phát tiếp luôn) • Giữ OK / Menu trên phim ở Xem tiếp, Lịch sử xem: xoá khỏi lịch sử • Mục **Người xem: …** đầu menu: đổi người • Back: về menu bên trái, Back lần nữa để thoát |
| Chi tiết phim | OK: xem tiếp / xem tập mới nhất • ▼: vào danh sách tập (ô xanh = đã xem) • Số 0–9 hoặc nút **Đến tập…**: nhảy tới tập theo số • **＋ Theo dõi**: báo khi phim có tập mới |
| Đang xem phim | OK/Space: dừng–phát • ◀ ▶: tua (giữ để tua nhanh) • ▲: xem thời gian • ▼/Menu: đổi server (kèm điểm từng server), đổi tập, **Thu nhỏ vào góc**, tốc độ, khung hình (Vừa / Lấp đầy), hẹn giờ tắt, nhạc mở đầu • Số 0–9: nhảy tới 0–90% • CH+/CH−, N/P: tập sau/trước • Phím Window (nếu remote có): thu nhỏ • Back: thoát |
| Phim đang thu nhỏ (cửa sổ nhỏ) | Đầu menu: **▶ Phóng to: …** / **✕ Tắt phim thu nhỏ** • Phím phát / dừng / tua / tập sau / tập trước của remote (nếu có): điều khiển phim nhỏ • Chạm vào cửa sổ nhỏ: phóng to |
| Gợi ý đổi server (hiện khi video giật nhiều) | OK: chuyển sang server được gợi ý, xem tiếp đúng chỗ • Back: bỏ qua |
| Truyền hình · Radio — đang xem | ▲ ▼ / CH+ CH−: kênh trước / sau (khi đang ẩn nút) • Số 0–9: nhảy tới kênh theo số • OK: hiện nút (☰ Kênh, « Kênh trước, Tạm dừng, Kênh sau », ☆ Yêu thích, Lịch phát sóng) • Back: về lưới kênh |
| Duyệt web | Mũi tên: di chuyển con trỏ (chạm mép thì cuộn) • OK: bấm • CH+/CH−: cuộn nhanh • Menu: tải lại • Back: lùi trang |

Bàn phím rời (điện thoại / TV box cắm bàn phím): **ESC = Back** ở mọi màn hình (từ 1.9.2 app tự xử lý — `escapeAsBack`
trong `Ui.kt` — không trông vào việc Android tự đổi ESC thành Back, vì Android chỉ đổi khi không ai nhận ESC trước:
WebView chuyển ESC cho trang web, ô nhập / bàn phím ảo cũng có thể nhận). Thử bằng `adb shell input keyevent ESCAPE`
thì trên TX3 chỉ thấy phần app tự xử lý: bảng phím ảo `Virtual.kcm` không đổi ESC thành Back.

## Màn hình cảm ứng (từ 1.9.3)

Cho TV box nối màn cảm ứng và điện thoại — chạm thay remote lúc nào cũng được, remote / bàn phím vẫn dùng như cũ:

- **Xem phim:** chạm vào phim để hiện / ẩn thanh nút: Tập trước • ◀◀ 10 giây • Dừng / Phát • 10 giây ▶▶ • Tập sau •
  Menu (như ▼ trên remote) • Thoát; kéo thanh thời gian để tua. Chạm đúp nửa trái / phải màn hình: lùi / tới 10 giây.
  Thanh tự ẩn sau 5 giây (phim đang dừng thì ở lại).
- **Cử chỉ khi xem** (từ 2.4.3, như bản iPhone): giữ tay — xem nhanh 2× tới khi nhấc tay; vuốt ngang — tua (hiện giờ tới;
  hết bề ngang = 2 phút); vuốt dọc nửa trái — độ sáng (chỉ trong trình phát), nửa phải — âm lượng; chụm / mở hai ngón —
  vừa màn / lấp đầy. Vuốt dọc bắt đầu sát mép trên / dưới (40dp) để dành cho điện thoại.
- **Các màn khác:** chạm, vuốt, giữ (xoá khỏi lịch sử) như điện thoại; có nút **‹ Quay lại** ở góc trên (trang chủ:
  **Thoát**; Duyệt web: góc dưới trái). Nút chỉ hiện khi đang dùng cảm ứng, bấm remote là ẩn.

## Điện thoại Android (từ 2.4)

Cùng một tệp APK với bản TV. Máy không phải TV (không có chế độ TV / leanback) thì app xoay theo máy (theo cả khoá xoay
của điện thoại); TV / TV box vẫn luôn nằm ngang như cũ.

- **Cầm dọc — màn chính** (giống bản iPhone): thanh trên cùng ☰ · tên mục · tên trang đang dùng; bấm **☰** để mở menu
  trượt ra từ bên trái (chạm ra ngoài / chọn mục / Back là đóng). Lưới phim 3 cột. Không có nút "Thoát" — bấm Back của
  điện thoại hai lần.
- **Cầm dọc — chi tiết phim:** poster nhỏ, hàng nút (Xem tiếp, Xem từ tập 1, Theo dõi…) xuống dưới rộng cả màn, 4 cột tập.
- Cầm dọc, nút **‹ Quay lại** (chi tiết phim, Cài đặt) nằm trên một dải riêng ở trên cùng — nội dung cuộn không bị nút che.
- **Cài đặt:** hàng nút tự xuống dòng (cả trên TV khi hàng quá dài), nút chữ dài hiện 2 dòng; cầm dọc thì ô proxy xếp dọc.
- **Xem phim:** trình phát luôn nằm ngang, ẩn thanh điều hướng của điện thoại (vuốt từ mép màn để hiện lại một lúc).
  Màn dài hơn 16:9: video của trang phát tràn khung (trang đặt cao = ngang × 9/16) thì app ghim vừa màn, giữ tỉ lệ (từ
  2.4.2 — `fitScreen` / `.chimto-pin` trong `player-agent.js`, dùng chung bản iPad / iPhone).
- Xoay lúc đang dùng: màn tự đổi bố cục, không tải lại. Màn hẹp = bề ngang dưới 600dp (điện thoại cầm dọc); điện thoại
  cầm ngang / máy tính bảng dùng bố cục như TV.
- Android 15: nội dung chừa chỗ tai thỏ / lỗ camera và thanh điều hướng (chỗ thanh điều hướng cùng màu nền app); Duyệt web
  chừa chỗ bàn phím ảo. Đã thử trên vivo X200 Pro (Android 15).

## Người xem (từ 2.0)

TV / iPad dùng chung cả nhà: mỗi người một hồ sơ, chọn ở màn **Ai đang xem?**.

- **Riêng từng người:** lịch sử xem, hàng Xem tiếp, chỗ đang xem dở, ô tập đã xem, phim theo dõi, trang phim đang dùng,
  server ưu tiên (vd bố Thuyết Minh, con Vietsub), Xem riêng, bước tua, tự chuyển tập, khung hình. **Dùng chung:** danh
  sách trang phim, proxy, DNS mã hoá, dữ liệu duyệt web (cookie), điểm server (đo theo TV), mốc nhạc mở đầu, cập nhật.
- Lịch sử có từ trước là của người xem đầu tiên **Cả nhà** (đổi tên được). Thêm người ở **Cài đặt → Người xem** (tối đa
  8, mỗi người một màu); người mới bắt đầu với trang phim + cài đặt xem của người đang dùng, lịch sử trống.
- Nhà có từ 2 người: mở app — và quay lại app sau 30 phút không dùng — thì hỏi **Ai đang xem?** (tắt được: "Hỏi «Ai đang
  xem?» khi mở app"). Đổi người lúc nào cũng được: mục **Người xem: …** đầu menu (iPad: tên người xem ở đầu menu). Từ TV 2.23,
  quay lại sau 30 phút ở bất kỳ màn nào (Truyền hình, trang phim, trình phát…) cũng về màn chính hỏi người xem; thông báo nhắc
  giờ phát cũng hỏi người xem trước khi mở kênh.
- **Mã PIN** 4 số, bật / tắt riêng từng người (Cài đặt → chọn người → Đặt / Đổi / Tắt mã PIN): người có mã phải nhập đúng
  mới mở hồ sơ, sửa hay xoá. App chỉ lưu mã băm. Người đang dùng có mã thì mở app luôn phải nhập mã (kể cả khi tắt hỏi
  "Ai đang xem?"). Quên mã: chỉ xoá dữ liệu app (mất lịch sử, cài đặt) mới mở lại được — PIN để trẻ khỏi vào nhầm hồ sơ
  người lớn, không phải mật khẩu bảo mật. Màn «Ai đang xem?» đang chặn (người đang dùng có mã): «Sửa người xem…» / «Quản lý
  người xem…» chỉ mở phần Người xem (TV 2.23 / iPad · iPhone · Mac 1.23; Windows / Linux không mở).
- Đổi người lúc phim đang thu nhỏ: app lưu chỗ xem cho người cũ rồi đóng phim đó.

## Đồng bộ trong nhà (từ 2.2)

TV và iPad / iPhone (bản 1.3+) cùng mạng Wi‑Fi đồng bộ với nhau: xem dở trên TV thì mở iPad xem tiếp đúng chỗ, và ngược lại.

- **Ghép máy:** TV: Cài đặt → **Đồng bộ với iPad / iPhone…** (hiện mã ghép 4 số); iPad / iPhone: Cài đặt → **Đồng bộ trong
  nhà** (cũng hiện mã) → chọn máy kia trong danh sách «Ghép với máy khác» rồi nhập mã đang hiện trên máy đó. Mã chỉ dùng được
  lúc màn đồng bộ đang mở, dùng một lần; đoán sai 5 lần thì đổi mã, sai tổng cộng 20 lần thì ngừng cho ghép tới khi mở lại
  màn đồng bộ (từ TV 2.23 / iPad · Mac 1.23 / Windows 1.21 / Linux 1.7). Mạng chia nhiều lớp (máy không tự thấy nhau) thì gõ địa
  chỉ IP của máy kia. Lần đầu iPad / iPhone hỏi cho phép tìm thiết bị trong mạng cục bộ: chọn Cho phép.
- **Đồng bộ gì:** lịch sử xem, hàng Xem tiếp, chỗ đang xem dở, tập đã xem, phim theo dõi (số tập đã thấy), danh sách trang
  phim. Người xem đầu tiên của hai máy ghép với nhau, người khác ghép theo tên (vd «Bố» ↔ «Bố»); người chỉ có ở một máy
  thì không đồng bộ. Cài đặt, mã PIN, giới hạn giờ xem không đồng bộ.
- **Khi nào:** mở app, xem xong quay ra, theo dõi / bỏ theo dõi, xoá khỏi lịch sử (tắt được: «Tự đồng bộ»); nút **Đồng bộ
  ngay**. Mỗi bên gộp theo lúc xem mới nhất; phim xoá khỏi lịch sử / bỏ theo dõi / trang bỏ khỏi danh sách ở máy này cũng
  biến mất ở máy kia (trừ khi máy kia xem lại sau đó). iPad / iPhone chỉ trả lời khi app đang mở; TV trả lời khi app còn chạy.
- **Bỏ ghép:** TV chọn máy trong danh sách → Bỏ ghép; iPad vuốt trái máy đó.

## Giới hạn giờ xem (từ 2.1)

**Cài đặt → Người xem → Giới hạn giờ xem…** (iPad từ 1.2): lần đầu đặt **mã PIN phụ huynh** (4 số, nhập hai lần — khác mã
PIN của từng người xem), rồi chọn cho từng người:

- **Mỗi ngày được xem:** không giới hạn, 30 / 45 phút, 1 giờ, 1 giờ 30 phút, 2 giờ, 3 giờ — chỉ đếm lúc phim thật sự chạy
  (không tính lúc dừng, lúc chờ tải); sang ngày mới đếm lại.
- **Giờ đi ngủ:** 19:30 – 23:00 — từ giờ đó tới 6 giờ sáng không xem được.
- Còn 5 phút thì trình phát nhắc; hết giờ thì phim dừng, màn **Hết giờ xem**: người lớn nhập mã phụ huynh để cho xem thêm
  15 / 30 / 60 phút hoặc không giới hạn tới 6 giờ sáng, không thì **Thoát** (chọn sẵn để trẻ khỏi bấm nhầm).
- Đã có giới hạn thì thêm / xoá người xem cũng phải nhập mã phụ huynh (khỏi lách bằng hồ sơ mới); xoá mã phụ huynh chỉ
  được khi không còn ai bị giới hạn. Người lớn nên đặt mã PIN cho hồ sơ của mình để trẻ không chuyển sang được.

## Thu nhỏ phim / hình trong hình (từ 2.0)

Lúc xem nhấn ▼ → **Thu nhỏ vào góc** (hoặc phím Window của remote): phim chạy tiếp ở góc màn hình, vẫn chọn phim khác.

- **TV / máy có hình trong hình của Android** (điện thoại, TV box đủ RAM): cửa sổ nhỏ của hệ thống, nổi được cả trên app
  khác, có nút lùi 10 giây / phát–dừng / tập sau. Bấm Home lúc đang phát là tự thu nhỏ (Cài đặt → Phát video → "Bấm Home
  khi đang xem").
- **TV không có** — nhiều TV box ít RAM (TX3: Android tự tắt dù vẫn khai báo có), nhiều TV như Skyworth (hãng tắt): cửa
  sổ phim nhỏ ngay trong app, góc dưới bên phải màn đang mở (trang chủ, trang phim, Cài đặt…), đi lại các màn như thường.
  Không nổi lên app khác được: bấm Home thì phim dừng (mở lại app vẫn nằm ở góc), thoát app (Back 2 lần) thì phim tắt.
- Đầu menu bên trái lúc có phim thu nhỏ: **▶ Phóng to: …** và **✕ Tắt phim thu nhỏ**; phím phát / dừng / tua / chuyển tập
  của remote (nếu có) điều khiển phim nhỏ; chạm vào cửa sổ nhỏ (màn cảm ứng) để phóng to.
- Chỉ có một trình phát: chọn phim khác lúc đang thu nhỏ thì phim đó mở ngay (lưu chỗ xem phim cũ). Đang thu nhỏ vẫn tự
  sang tập, nhớ chỗ xem, hẹn giờ tắt; gợi ý đổi server thì để lúc phóng to.

## Phim theo dõi và nhạc mở đầu (từ 1.9)

- **Theo dõi:** trong trang phim bấm **＋ Theo dõi**. Mỗi lần mở trang chủ (tối đa 30 phút một lần) app hỏi lại trang
  các phim đang theo dõi; phim ra tập mới thì đầu trang chủ có hàng **Có tập mới** (vd "Tập 166 mới"), menu ghi
  "Theo dõi (1 mới)" và hiện thông báo. Mở phim (hoặc phát phim đó) là hết "mới". Mục menu **Phim theo dõi** liệt kê
  tất cả; giữ OK / nhấn Menu trên một phim để bỏ theo dõi. App chỉ báo khi đang mở (không chạy ngầm khi tắt app).
- **Nhạc mở đầu:** lúc xem nhấn ▼ → hàng **Nhạc mở đầu**: bấm **Hết nhạc ở …** đúng lúc hết nhạc (nhạc không nằm ngay
  đầu tập thì bấm **Bắt đầu ở …** lúc nhạc bắt đầu trước). Mốc lưu cho cả phim: các tập sau vừa chạy tới mốc đầu (lệch
  tối đa 8 giây) là tự tua tới mốc hết, ◀ để xem lại. Xem tiếp từ giữa tập thì không tua; **Bỏ mốc** để tắt.

## Khi trang thay đổi

- **Đổi tên miền**: Cài đặt → nhập tên miền mới → Lưu (nút "Kiểm tra kết nối" cho biết đọc được bao nhiêu phim). Nếu tên miền cũ tự chuyển hướng, app tự thay tên cũ bằng tên mới trong danh sách (từ 2.1). Tên cũ bị nhà mạng chặn thì app không thấy chuyển hướng: bật **Vượt chặn nhà mạng** rồi mở lại trang cũ, hoặc gõ tên mới. Trang đã biết là đổi hẳn tên miền (phimmoir.fun → phimmois.fun, 11/2026) được app tự đổi trong mọi dữ liệu đã lưu khi mở app.
- **Trang mở mãi không được, dùng VPN thì vào được**: nhà mạng chặn theo tên trang — bật **Cài đặt → Vượt chặn nhà mạng** (từ 2.1).
- **Video không chạy / hay giật**: trong lúc xem nhấn ▼ → chọn server khác (từ 2.6 có cả **KKPhim** cho yanhh3d /
  hoathinh3d / hhkungfu). App nhớ server chọn lần cuối và chấm điểm
  từng server theo những lần xem trên chính TV đó (mở mất bao lâu, giật nhiều hay ít). Server đang giật nhiều thì app
  gợi ý server khác cùng ngôn ngữ, nhấn OK để chuyển. Báo "TV rớt …% khung hình" nghĩa là TV xử lý không kịp, đổi
  server không đỡ.
- **Trang chậm / bị chặn**: mở **Đổi trang phim** để xem trang nào nhanh. "✗ không vào được" = không kết nối được;
  "không đọc được phim" = vào được nhưng không có danh sách phim (có thể là trang chặn của nhà mạng).
- **Nguồn chết, app tự bỏ qua (bản sắp tới)**: nguồn phim lỗi 3 lần liên tiếp thì app cho nghỉ (30 phút, rồi 2 giờ, rồi 6 giờ)
  và bỏ qua khi tìm kiếm; nguồn nghỉ hiện "Đang nghỉ tới HH:mm" trong danh sách trang. `hoathinh3d.pw` nghỉ thì app gợi ý
  dùng bản song sinh `hoathinh3d.ee`. Mọi nguồn đều nghỉ thì màn tìm kiếm có nút "Thử lại ngay".
- **Trang đổi giao diện** (app không đọc được danh sách): dùng mục **Duyệt web** để xem bằng con trỏ.

## DNS mã hoá (DoH / DoT, bật sẵn từ 2.11)

**Cài đặt → DNS mã hoá** (TV từ 1.9.1; bật sẵn từ TV 2.11 / iPad 1.11 / Windows 1.8 — máy đang dùng cũng tự bật một lần khi cập
nhật, sau đó ai tắt thì giữ tắt). App hỏi địa chỉ trang qua DNS mã hoá thay cho DNS nhà mạng / bộ lọc DNS trong nhà, theo thứ tự:

1. DoH (DNS qua HTTPS): NextDNS (hồ sơ riêng của app) → Cloudflare → Google
2. DoT (DNS qua TLS, cổng 853): NextDNS → Cloudflare → Google
3. DNS của máy — **app không bao giờ hỏng vì DNS mã hoá bị chặn**

Máy chủ nào bị chặn / không trả lời thì nghỉ 2 phút, app hỏi máy chủ sau. **Từ 2.11.1 / iPad 1.11.1 / Windows 1.8.1:** NextDNS dùng máy chủ gần mạng nhà nhất (đo 11/2026 từ mạng Viettel: IP anycast bị đưa sang Hồng Kông, NextDNS có máy
chủ Hà Nội nhanh gần gấp đôi) và app giữ kết nối tới máy chủ DNS để dùng lại — mỗi lần tìm địa chỉ trang còn ~20–100 ms
thay vì ~200 ms trở lên. Tên miền không có (NXDOMAIN) là trả lời thật — app không hỏi máy chủ khác.
**Từ 2.19 / iPad · Mac 1.19 / Windows 1.17 / Linux 1.3:** máy chủ trả địa chỉ bị chặn (0.0.0.0, 127.x, `::` — vd hồ sơ NextDNS chặn nhầm
máy chủ video `v.lumenbox.top` của dexter.pw) thì app hỏi máy chủ sau (Cloudflare → Google) thay vì dừng ở câu trả lời đó (trước đây
coi là trả lời thật nên phim đứng hình). Nhà mạng không đọc / sửa được truy vấn DNS, nhưng vẫn thấy tên trang lúc kết nối (phần
đó do [Vượt chặn nhà mạng](#vượt-chặn-nhà-mạng-từ-21) lo) và IP đích. Đang bật proxy với «DNS của proxy» thì proxy tự hỏi DNS.
**Từ 2.23 / iPad · Mac 1.23 / Windows 1.21 / Linux 1.7:** app giữ **mọi** địa chỉ máy chủ DNS trả (trước chỉ giữ địa chỉ đầu); kết
nối thẳng thử lần lượt tối đa 4 địa chỉ (4 giây mỗi địa chỉ, địa chỉ cuối 10–15 giây), hết thì thử địa chỉ DNS của máy (khác các địa
chỉ đã thử, không phải địa chỉ chặn) — CDN / dịch vụ rút gọn link có một địa chỉ chết không còn làm hỏng tới hết thời hạn nhớ, mạng chỉ
có IPv6 / NAT64 vẫn vào được. Tên miền sai (nhãn rỗng, dài quá 63 byte) không làm máy chủ DNS nào bị coi là hỏng.

Tắt DNS mã hoá mà vẫn bật Vượt chặn: DNS của máy trả 0.0.0.0 / :: (bị chặn) hoặc không trả lời thì app vẫn hỏi lại qua chuỗi
trên — vd ảnh bìa CLB Phim Xưa (`clbphimxua.com`) bị bộ lọc DNS trong nhà chặn.

**Nhận ra địa chỉ trang cảnh báo (từ 2.17 / iPad 1.17 / Windows 1.15):** có nhà mạng chặn bằng DNS theo kiểu trả về địa chỉ
của trang cảnh báo / 127.0.0.1 thay cho địa chỉ thật (đo 13/11/2026: DNS Viettel trả đúng 127.0.0.1 cho các trang bị chặn). Khi
Vượt chặn bật mà DNS mã hoá tắt, app (1) xét **mọi** địa chỉ trong câu trả lời — có một địa chỉ bị chặn (0.0.0.0, 127.x, ::…)
là coi cả câu trả lời bị chặn; (2) nhớ địa chỉ DNS máy trả cho từng tên miền gốc — cùng một địa chỉ mà trả cho **hai trang khác
nhau** thì nhiều khả năng là trang cảnh báo: hỏi lại qua DNS mã hoá cho trang thứ hai, và cả trang đầu ở lần sau. Hai trang thật
dùng chung máy chủ (CDN) cũng bị hỏi lại — chỉ chậm thêm một lần hỏi, kết quả vẫn đúng. Code: `Socks5.blockedAnswer` /
`sharedAnswer` (TV), `Doh.Unblocked` / `SharedAnswer` (Windows), `Doh.unblocked` / `sharedAnswer` (iPad); bản thử:
`/dnsblock?hosts=a,b&ip=203.0.113.9` giả DNS trả cùng một địa chỉ cảnh báo.

## Vượt chặn nhà mạng (từ 2.1)

**Cài đặt → Vượt chặn nhà mạng** (iPad từ 1.2; **bật sẵn mức 1 từ 2.11 / iPad 1.11 / Windows 1.8** — máy đang dùng cũng tự bật
một lần khi cập nhật, đang mức 2 thì giữ, sau đó ai tắt thì giữ tắt). Một số nhà mạng chặn trang phim bằng cách đọc **tên trang**
trong gói đầu tiên của kết nối HTTPS (TLS ClientHello, phần SNI): kết nối tới địa chỉ thì được nhưng bắt tay HTTPS treo
rồi đứt, đổi DNS / DNS mã hoá không đỡ, dùng VPN thì vào được (đo ở mạng nhà 11/2026: phimmoir.fun treo 15 giây rồi lỗi,
cùng địa chỉ với tên trang khác thì vào ngay). Bật mục này: mọi kết nối của app đi qua cổng nội bộ (như proxy), gói bắt
tay đầu tiên được chia nhỏ — gửi riêng byte đầu, tên trang thành từng mẩu 2 byte — nên máy soi của nhà mạng không đọc
được tên trang; trang web nhận đủ, đúng thứ tự. Không cần VPN hay proxy; dùng được cùng DNS mã hoá và proxy. Trang không
vào được (quá giờ / lỗi SSL) thì app gợi ý bật mục này.

**Mức 2 — đảo thứ tự** (từ 2.3 / iPad 1.4; TV: bấm nút đổi vòng Tắt → Mức 1 → Mức 2, iPad: chọn mức): dành cho khi mức 1
không còn lọt (máy soi của nhà mạng ghép các mẩu lại). Như mức 1, thêm: byte đầu của gói bắt tay gửi với TTL 1 — chết
ngay ở router trong nhà, không tới nhà mạng; phần sau đi trước, trang giữ lại chờ; hệ điều hành thấy byte đầu chưa được
xác nhận thì tự gửi lại với TTL bình thường → byte đầu tới sau. Máy soi thấy gói bắt tay thiếu đầu, sai thứ tự. Chậm thêm
khoảng 10–40 ms mỗi kết nối. Không cần root / VPN. Qua proxy thì dùng cách mức 1 (proxy nhận đủ theo thứ tự rồi mới gửi
tiếp). Máy soi nào ghép đủ cả luồng theo thứ tự rồi mới đọc thì vẫn có thể thấy tên trang.

**Mức 2 trên Windows (sửa ở Windows 1.13):** Windows gửi lại *mọi* byte chưa được xác nhận trong một gói (Android / Linux chỉ gửi
lại đúng byte bị mất), nên làm như bản TV thì gói gửi lại chứa nguyên gói bắt tay có tên trang — đo 12/11/2026: Mức 2 bị chặn
trong khi Mức 1 qua. Từ 1.13 bản Windows gửi theo nhịp riêng: byte đầu (TTL 1), ba byte kế mỗi byte một gói, **chờ trang xác
nhận** (lúc đó Windows đã gửi lại 4 byte đầu, chưa có tên trang), rồi mới gửi phần còn lại như Mức 1. Chậm thêm khoảng 0,1 giây
mỗi kết nối mới. Windows 1.12 trở về trước: dùng Mức 1, hoặc cập nhật.

**Tự lên Mức 2 (từ 2.17 / iPad 1.17 / Windows 1.15):** đang ở Mức 1, đi thẳng (không qua proxy), app gửi gói bắt tay đã chia
nhỏ rồi chờ trang trả lời byte đầu tiên tối đa 4 giây. Trang im lặng hoặc cắt kết nối (dấu hiệu máy soi vẫn ghép được tên trang)
thì app tự kết nối lại và gửi lại theo **Mức 2 cho riêng trang đó** (chờ tối đa 20 giây); lọt thì nhớ tên miền gốc 7 ngày
(`unblock_l2` trong cài đặt của app), các lần sau đi Mức 2 ngay — không phải vào Cài đặt đổi mức. Chỉ lần đầu chậm khoảng 4
giây; đo 13/11/2026 với máy soi Viettel (giả «Mức 1 không lọt»): lần đầu 4,4–4,6 s, các lần sau 0,3–0,6 s trên TV, Windows,
iPhone. Mức 2 gửi được thật (TTL 1 đặt được) mới nhớ. Windows: cả kết nối của WebView2 (qua cổng nội bộ) lẫn kết nối riêng của
app (HttpClient). Bản thử: `/unblockhang?hosts=…` (lần thử Mức 1 gửi nguyên gói — như máy soi ghép mẩu), `/level2` xem / `?clear=1`
xoá danh sách trang đã nhớ.

**Cắt cả HTTP thường (từ 2.17 / iPad 1.17 / Windows 1.15):** trang mở bằng `http://` cũng bị máy soi đọc dòng `Host:` — app
chia yêu cầu HTTP đầu tiên quanh dòng đó (byte đầu riêng, «Ho» / «st:» cùng dấu cách tách nhau, tên trang từng mẩu 2 byte). Đo 13/11/2026:
HTTP thường tới trang bị chặn qua app 0,3–0,7 s, gửi thẳng từ máy tính thì treo 15 s.

iPad / iPhone: app nằm nền lâu thì iOS có thể thu hồi cổng nội bộ (vượt chặn / proxy) — từ 1.8.2 quay lại app là tự mở lại
cổng, đúng số cổng cũ (trước đó phải tắt app mở lại mới vào được trang). Code: `AppProxy.revive` (lúc app `active`),
`Socks5Bridge.listening` (thử kết nối vào chính cổng); vòng `acceptLoop` thấy accept lỗi liền 20 lần thì thôi, khỏi quay
vòng ăn CPU. Bản thử: `/proxy?break=1` giả ổ cắm bị thu hồi.

## Proxy (SOCKS5 / Shadowsocks)

**Cài đặt → Proxy** (SOCKS5 từ 1.8.0, mặc định tắt; iPad từ 1.2. **Shadowsocks** từ 2.13 / iPad 1.13 / Windows 1.10):

- **Kiểu: SOCKS5 / Shadowsocks.** SOCKS5 không mã hoá — nhà mạng thấy tên trang, tên đăng nhập / mật khẩu proxy.
  **Shadowsocks** mã hoá cả đường tới máy chủ (vd lối vào Shadowsocks của **3X-UI** / Xray): nhà mạng chỉ thấy dữ liệu ngẫu
  nhiên. Mỗi kiểu giữ máy chủ / khoá riêng; Bật / Tắt, DNS, «Dùng cho» dùng chung.
- **Shadowsocks:** dán link `ss://` (3X-UI: nút Copy / QR của người dùng) vào ô máy chủ (iPad: thêm nút «Dán link ss:// từ bộ
  nhớ tạm»; Windows: ô «Dán link») là app tự điền máy chủ, cổng, kiểu mã hoá, khoá. TV: nên dán bằng bàn phím của app Google
  TV trên điện thoại. Kiểu mã hoá: `2022-blake3-aes-256-gcm` / `2022-blake3-aes-128-gcm` (mặc định 3X-UI, máy chủ nhiều người
  dùng: khoá dạng `khoá-máy-chủ:khoá-người-dùng`), `2022-blake3-chacha20-poly1305` (một người dùng), `aes-256-gcm`,
  `aes-128-gcm`, `chacha20-ietf-poly1305` (TV: Android 9+; Windows: chỉ khi Windows có ChaCha20 — Windows 10 thường không). Chỉ
  TCP thường: trong 3X-UI để Transmission = TCP, Security = None, header None (link ws / grpc / tls / plugin bị báo chưa hỗ trợ).
  SS 2022 cần giờ trên máy đúng (lệch tối đa 30 giây) — «Kiểm tra proxy» không qua thì xem giờ có lệch không và báo. Khoá lưu
  mã hoá (Keystore / Keychain / DPAPI). TV box yếu xem «Trình phát VSMOV» qua Shadowsocks có thể giật — chọn server «HLS».

- Nhập máy chủ, cổng, tên đăng nhập / mật khẩu (bỏ trống nếu proxy không cần), hoặc dán nguyên
  `socks5://user:pass@máy-chủ:cổng`. **Kiểm tra proxy** thử ngay (chưa cần lưu): báo IP ra ngoài, nơi đặt máy, thời
  gian. **Proxy: Bật / Tắt** — tắt thì app đi mạng mặc định của TV.
- **DNS: của proxy** (proxy tự tìm địa chỉ trang — vượt được chặn tên miền của nhà mạng) / **của thiết bị** (TV tự tìm
  rồi chỉ gửi IP cho proxy).
- **Dùng cho: toàn bộ app** (trang, ảnh, video, kiểm tra cập nhật) / **chỉ trang phim** (chỉ các trang trong danh sách;
  video, ảnh từ CDN, GitHub đi thẳng mạng nhà — đỡ tốn proxy).
- Proxy lỗi (chết, sai mật khẩu) thì app báo rõ, **không tự đi thẳng**; màn hình chính ghi "· proxy" khi đang bật.
  Nhiều proxy nhận mọi mật khẩu ở bước đăng nhập rồi mới từ chối mở kết nối ("không cho phép") — app báo "thường do sai
  tên đăng nhập / mật khẩu" (từ 2.1). Máy chủ video có thể chặn IP của proxy (đã gặp với CDN của KK Phim trên
  phimmois.fun): video lỗi khi bật proxy thì chọn "chỉ trang phim".
- **iPad** (từ 1.2): mật khẩu lưu trong Keychain; ô mật khẩu không tự viết hoa, nút con mắt để xem lại chữ đã gõ.
- Mật khẩu proxy (từ 1.9.1) lưu mã hoá bằng khoá trong Android Keystore — chép được file dữ liệu của app cũng không
  đọc được; Android 5 vẫn lưu chữ thường trong bộ nhớ riêng của app.

## Riêng tư và dữ liệu duyệt web

- **Xoá dữ liệu web** (menu chính, ngay trên Cài đặt — từ 1.8.1): xoá cookie, dữ liệu các trang đã lưu (localStorage,
  IndexedDB…), bộ nhớ đệm và mật khẩu HTTP đã nhớ của trình duyệt trong app. Lịch sử xem, chỗ đang xem dở, điểm
  server, cài đặt và proxy giữ nguyên. **Cài đặt → Dữ liệu → "Xoá ảnh & dữ liệu duyệt web"** làm việc tương tự và xoá
  thêm ảnh bìa đã lưu.
- **Cài đặt → Dữ liệu** (từ 1.8.2; từ 2.0 riêng từng người xem): **Xem riêng** — không ghi phim đã xem và chỗ đang xem (chỗ xem chỉ giữ trong bộ nhớ
  tới khi tắt app; màn hình chính ghi "· xem riêng"); **Tự xoá dữ liệu web khi rời app** — xoá như mục trên mỗi khi rời
  app (Home, Back thoát), trừ lúc trình phát còn mở giữa chừng; app bị tắt trước khi kịp xoá thì lần mở sau tự xoá.
- **Xoá một phim khỏi lịch sử:** giữ OK (hoặc nhấn Menu) trên phim ở hàng Xem tiếp / mục Lịch sử xem — xoá cả chỗ
  đang xem các tập của phim đó.
- Từ 1.8.2 app không cho sao lưu dữ liệu (lịch sử xem, mật khẩu proxy, cookie) lên đám mây, không chuyển sang máy mới
  và không lấy ra được bằng `adb backup`; WebView không gửi số liệu sử dụng / chẩn đoán của app về Google.
- **DNS mã hoá** (Cài đặt, từ 1.9.1; bật sẵn từ 2.11) — xem [DNS mã hoá](#dns-mã-hoá-doh--dot-bật-sẵn-từ-211).
- Chặn quảng cáo / theo dõi (`AdBlock.kt`): danh sách cũ + những gì đo được trên 5 trang (11/2026): thống kê
  Cloudflare, JW Player, Ahrefs, quảng cáo Adcash, tên miền quảng cáo bật cửa sổ của hoathinh3d. Không chặn thứ trình
  phát cần (JW tải từ `ssl.p.jwpcdn.com`, giấy phép `entitlements.jwplayer.com`, video trên CDN).
- Trang phim thấy app như một trình duyệt Chromium trên Android: app gửi chung một User-Agent rút gọn
  (`Android 10; K … Chrome/<bản chính>.0.0.0`), không có tên mẫu TV hay số bản build Android; client hints ghi
  "Chromium" thay vì "Android WebView". Khi app tự tải trang hộ trình phát thì không gửi tên gói app. Riêng các yêu cầu
  do WebView tự gửi, WebView 138 trên TV thử vẫn kèm `X-Requested-With: vn.mtv.tv` (app đã tắt tính năng này nhưng
  bản WebView đó chưa làm theo).

## Dựng lại

```powershell
.\build.ps1                      # chỉ dựng APK
.\build.ps1 -Install <IP-tivi>   # dựng + cài + mở trên tivi
```

Cần JDK 17 (`%USERPROFILE%\.jdks\jdk-17.0.20.1+1`) và Android SDK (`%LOCALAPPDATA%\Android\Sdk`).
Thư mục `keys\` chứa khoá ký app — **giữ lại**, mất khoá thì bản mới không cài đè lên bản cũ được. Cũng trong `keys\`: `nextdns.txt` — mã hồ sơ NextDNS của app (một dòng; TV / Windows đóng vào bản dựng, không có thì
DNS mã hoá bỏ NextDNS; bản iPad lấy mã từ secret `NEXTDNS_ID` của repo).

**Bản gỡ lỗi Android** (`gradlew assembleDebug` → `app-debug.apk`): mã gói `vn.mtv.tv.debug`, tên "MTV Debug",
cài song song bản thật (ký bằng khoá debug của máy dựng). Có **cổng gỡ lỗi 8790** trong mạng LAN (`app/src/debug/` —
bản phát hành không có) để thử trên điện thoại khi không có adb: `GET /info` (màn, hướng, cỡ dp, khoảng chừa tai thỏ),
`/shot?scale=0.5` (ảnh PNG, PixelCopy), `/views` (chữ + toạ độ), `/tap?x=&y=`, `/tapText?t=…`, `/swipe?x1=&y1=&x2=&y2=`,
`/key?k=BACK`, `/orient?o=portrait|landscape|auto`, `/open?s=settings`, `/js?c=…` (chạy JS ở khung trên cùng của WebView —
vd `JSON.stringify(__chimtoState.box)`: cỡ khung trang + khung video, kiểu co giãn, đã ghim chưa). Thử giao diện điện thoại trên TV box: tạo tệp
`files/force_phone` (+ `force_portrait` / `force_landscape`) bằng `adb shell run-as vn.mtv.tv.debug touch …`.

**Bản Windows:** `.\windows\build.ps1` → chạy test (`windows/ConBangTV.Tests`, cùng ca với test của TV / iPad) rồi đóng
gói một tệp tự chạy `dist\MTV-Windows-<bản>.exe` (~114 MB, kèm .NET, nén). Cần .NET 8 SDK (đã cài riêng cho người
dùng ở `%LOCALAPPDATA%\Microsoft\dotnet` — script tự đặt `DOTNET_ROOT`). Số bản: `<Version>` trong
`windows/ConBangTV/ConBangTV.csproj`. Bản Debug (`dotnet build windows\ConBangTV\ConBangTV.csproj`) có **cổng gỡ lỗi**
`http://localhost:8790` (chỉ máy này): `/info`, `/shot` (ảnh PNG cửa sổ), `/key?k=Down,Enter`, `/click?text=…` (bấm nút
theo chữ), `/type?text=…`, `/js?code=…` (chạy JS trong trình phát), `/log`, `/play?film=&ep=`, `/open?url=`. Biến môi
trường để thử: `CONBANG_MUTE=1` (tắt tiếng trình phát, chỉ bản Debug), `CONBANG_DATA_DIR` (thư mục dữ liệu riêng),
`CONBANG_UPDATE_API` (danh sách release giả để thử tự cập nhật).

**Bản iPad** dựng trên máy macOS của GitHub Actions (`.github/workflows/ios.yml`, repo công khai nên miễn phí) — không
cần Mac:

- Đẩy nhánh `ios` (đổi gì trong `ios/` hoặc các tệp JS dùng chung ở `app/src/main/assets/`) → test phần lõi trên macOS
  (`CoreTests`) + IPA bản thử (cấu hình Beta: mã gói `vn.mtv.tv.debug`, tên "MTV (thử)", có cổng gỡ lỗi trong
  mạng LAN, cổng 8790). Tải IPA ở artifact `MTV-iPad-<bản>-thu-<số lượt chạy>-ipa` của lượt chạy (`gh run download <id> -n MTV-iPad-<bản>-thu-<số lượt chạy>-ipa`).
- Phát hành thật: đẩy tag `ios-v<bản>` lên commit thuộc `main` → workflow tự tạo release `ios-v<bản>` (`--latest=false`) + cuốn chiếu `mtv_ios`, kèm IPA bản chính (`vn.mtv.tv`, "MTV", artifact `MTV-iPad-<bản>-ipa`). Dispatch tay cũng được: `gh workflow run ios.yml --ref ios -f build_release=true -f publish_release=true`.
- Project Xcode sinh bằng XcodeGen từ `ios/project.yml`; đọc HTML bằng SwiftSoup. IPA ký giả bằng `ldid` (không cần
  tài khoản Apple) → chỉ cài được bằng TrollStore.
- Icon: `node design/render.mjs ios j` (icon 1024 + logo trong app, không đụng ảnh của bản Android).
- **Dựng nhanh trên Mac trong nhà (từ 13/11/2026):** `.\ios\scripts\mac-build.ps1 [-Release] [-NoTest] [-SyncOnly]` gửi mã
  nguồn đang sửa trong máy (cả phần chưa commit) sang Mac qua SSH, chạy test lõi, dựng và đóng gói y như job IPA của CI (cùng
  `ios/scripts/package.sh`), kéo IPA về `dist\mac\` — không phải đẩy nhánh `ios`. Đăng nhập Mac đọc từ tệp ngoài repo
  (`..\_May_Test_App\info.txt` hoặc biến `CONBANG_MAC_INFO`: dòng tên máy có chữ «Mac», rồi dòng
  `địa-chỉ/tài-khoản/mật-khẩu`). Mac Sonoma 14.4 chỉ chạy
  được Xcode 15.4 (Swift 5.10, SDK iOS 17.5) — cũ hơn Xcode của CI, nên mã phải dựng được trên cả hai. Bản phát hành chính thức
  vẫn dựng trên GitHub.

## Phát hành bản mới (app tự cập nhật)

App (từ bản 1.3) tự hỏi GitHub Releases khi mở / quay lại màn hình chính (tối đa 2 giờ một lần). Có bản mới thì
tải APK ngầm, kiểm tra cùng gói + cùng chữ ký + số hiệu lớn hơn, rồi hỏi **Cài đặt ngay**.
Lần đầu Android hỏi cho phép MTV "cài ứng dụng không rõ nguồn" (app tự mở đúng trang cài đặt).
Android luôn yêu cầu bấm xác nhận cài; riêng Android 12+ thì từ lần thứ hai trở đi cập nhật hoàn toàn tự động.

### Repo `maptoan/MTV`

Repo **`maptoan/MTV`** được fork từ `conbangtv/ChimToTV` (tác giả `Circling5714`), sử dụng định danh gói `vn.mtv.tv`, tên hiển thị `MTV` và mã Downloader **`1806154`** (`aftv.news/1806154`). Toàn bộ URL tự cập nhật (`UPDATE_URL` trong `app/build.gradle.kts`, `releasesApi` trong `ios/ConBangTV/Sources/Core/UpdateCheck.swift`, `ReleasesApi` / `ReleasesPage` trong `windows/ConBangTV/Core/UpdateCheck.cs`, `RELEASES_API` / `RELEASES_PAGE` trong `linux/core/src/update_check.rs`) và link mời bạn bè (`Invite.kt` / `Invite.swift` / `Invite.cs` / `invite.rs` + test) đều trỏ thẳng về `maptoan/MTV`.

1. Tăng `versionCode` / `versionName` trong `app/build.gradle.kts`.
2. `.\build.ps1` → `dist\MTV-<phiên bản>.apk` (ký bằng `keys\` — phải cùng khoá thì app mới nhận).
3. `git push` tag `v<phiên bản>` → workflow `.github/workflows/android.yml` tự dựng và tạo release tag `v<phiên bản>`, **đánh dấu Latest**, đính kèm hai
   tệp giống hệt nhau: `MTV-<phiên bản>.apk` và `MTV.apk` (link cố định cho [link Downloader](#cài-trên-android-tv-bằng-downloader), mã `1806154`). Bộ tự
   cập nhật lấy tệp `.apk` đầu tiên, tên nào cũng được. Mục `## Có gì mới` trong ghi chú được hiện trong hộp thoại cập
   nhật trên TV. Dựng tay trong máy rồi đăng bằng `.\release.ps1 tv -Notes ghi-chu.md` vẫn được (dự phòng khi CI lỗi).

**Phát hành bằng CI, `release.ps1` là dự phòng — không gọi `gh release create` tay nữa.** Các bản phát hành của fork hiện dựng và đăng bằng GitHub Actions (`.github/workflows/android.yml`, `windows.yml`, `ios.yml`); `release.ps1` chỉ dùng khi dựng tay trong máy. Các nền tảng dùng chung một trang Releases, và hai
thứ đi theo release đang là **Latest**: app TV tự cập nhật (hỏi `releases/latest` rồi lấy tệp `.apk`) và link cố định
`…/releases/latest/download/MTV.apk`. Script đặt sẵn cờ theo nền tảng: `tv` luôn `--latest`, `windows` / `ipad` / `mac` / `linux` luôn
`--latest=false`. Trước khi đăng nó kiểm: ghi chú có `## Có gì mới`, tên tệp đúng số bản trong mã nguồn, code đã đẩy, tag chưa
có; riêng APK: đúng gói, đúng số bản, đúng chứng chỉ ký. Sau khi đăng: Latest phải là bản TV mới nhất (lệch thì tự trả về), tệp
trên GitHub khớp SHA-256 với tệp trong máy, bản TV thì tải thử qua link cố định. `-DryRun` chỉ in lệnh; `.\release.ps1
<tv|windows|ipad|mac|linux> -Verify` kiểm lại một bản đã đăng, không sửa gì.

**Link tải cố định của bản Windows / iPad / Mac / Linux** — luôn là bản mới nhất, như link APK (hiện chỉ link Windows đang sống; 3 link còn lại sẽ sống sau lần phát hành đầu tiên của từng nền tảng):

- `https://github.com/maptoan/MTV/releases/download/mtv_windows/MTV-Windows.exe`
- `https://github.com/maptoan/MTV/releases/download/mtv_ios/MTV-iPad.ipa`
- `https://github.com/maptoan/MTV/releases/download/mtv_macos/MTV-Mac.zip`
- `https://github.com/maptoan/MTV/releases/download/mtv_linux/MTV-Linux.deb`

Bản Windows / iPad / Mac / Linux không bao giờ là Latest nên không dùng được `…/releases/latest/download/…`; thay vào đó mỗi nền tảng có một
release «cuốn chiếu» với tag không đổi (`mtv_windows`, `mtv_ios`, `mtv_macos`, `mtv_linux`) và tệp tên cố định. `.\release.ps1 windows|ipad|mac|linux`
đăng bản có số xong thì tự chép tệp vào đó (tải lên dưới tên tạm rồi đổi tên — link chỉ gián đoạn chừng một giây), ghi vào ghi chú
của release đang là bản nào, rồi kiểm SHA-256 và tải thử link. `.\release.ps1 windows -FixedOnly` (hoặc `ipad`, `mac`, `linux`) chỉ chép tệp của
bản đã đăng vào link cố định — dùng khi link lệch. **Đừng đổi các tag / tên tệp này và đừng xoá các release đó**. Bộ tự cập nhật không nhìn thấy chúng: TV đọc `releases/latest`, Windows / iPad / Mac / Linux chỉ
nhận tag `win-v…` / `ios-v…` / `mac-v…` / `linux-v…`.

**Mã Downloader `1806154`** (aftv.news, trỏ vào link cố định) nằm ở sáu chỗ — đổi mã thì sửa cả sáu: `Invite.kt` (TV: màn «Mời
bạn bè cài app»), `Invite.swift` (iPad / iPhone), `Invite.cs` (Windows) và `invite.rs` (Linux) — Cài đặt → «Cài lên tivi / mời bạn bè»: mã to,
ba bước, nút gửi / chép hướng dẫn, không có mã QR —, `release.ps1` (mục «Cài mới trên Android TV» script tự thêm vào cuối ghi chú
mỗi bản TV; hộp cập nhật chỉ lấy «Có gì mới» nên không dài ra) và README. Tin nhắn gửi người quen (`MESSAGE` / `message`) giống
hệt nhau ở các bản — mỗi bản có test so đúng từng chữ. Mã QR của màn đó vẽ sẵn trong `Invite.QR` (không thêm thư viện vào app), mở
`…/blob/main/README.md#downloader` — neo `<a id="downloader">` ngay trên mục Downloader, đừng xoá. Đổi `Invite.GUIDE_URL` thì chạy
`InviteTest`: test dựng lại mã bằng ZXing (chỉ là phụ thuộc của test), báo lệch và in các hàng mới để dán vào; test thứ hai đọc
lại mã như điện thoại. Bản gỡ lỗi mở thẳng màn bằng `/open?s=invite`. Điện thoại / máy tính bảng có thêm nút «Gửi hướng dẫn…»
(`Invite.MESSAGE`, `ACTION_SEND`) — TV thì ẩn.

Release TV có hai tệp `.apk` không ảnh hưởng app: `Updater.kt` lấy tệp `.apk` đầu tiên, lưu bằng tên tự đặt,
chỉ kiểm mã gói + chữ ký + `versionCode` — không dựa vào tên tệp, cỡ hay hash.

**Bản iPad / iPhone** phát hành bằng tag riêng `ios-v<bản>` (vd `ios-v1.0`) và **không bao giờ đánh dấu "latest"**
(đẩy tag lên commit thuộc `main`, workflow `ios.yml` tự tạo release; dựng tay thì `.\release.ps1 ipad -Notes … -File MTV-iPad-<bản>.ipa`): app TV hỏi `releases/latest` rồi lấy tệp `.apk`,
release iPad mà thành latest thì mọi TV hết thấy bản mới. Bản iPad duyệt danh sách release, lấy tag `ios-v*` có tệp
`.ipa` (bỏ bản nháp / thử nghiệm) và mở `apple-magnifier://install?url=<link .ipa>` để TrollStore cài. Số bản ở
`MARKETING_VERSION` trong `ios/project.yml`; ghi chú phát hành cũng cần mục `## Có gì mới`.

**Bản Windows** cũng vậy: tag `win-v<bản>`, tệp `.exe`, **không bao giờ "latest"** (đẩy tag `win-v<bản>` → workflow `windows.yml`
tự dựng và phát hành; dựng tay thì `.\windows\build.ps1` rồi `.\release.ps1 windows -Notes …`).
App duyệt danh sách release, lấy tag `win-v*` có tệp `.exe`; tải về, kiểm đúng cỡ, đúng SHA-256 GitHub báo (`digest`),
đúng tên sản phẩm + số bản trong tệp, rồi đổi tên tệp đang chạy thành `.old`, đặt tệp mới vào chỗ cũ và mở lại app
(`--updated`; lần mở sau xoá `.old`). Thư mục chứa app không ghi được thì mở trang Releases để tải tay.

Link tải github.com lỗi (8/11/2026 máy chủ GitHub vùng Đông Nam Á trả 504 / 500 xen kẽ nhiều giờ) thì bản TV (từ 2.7) và
Windows (từ 1.4) tải cùng tệp qua API (`assets[].url` + `Accept: application/octet-stream`), thử lại cả hai đường sau 5 s rồi
15 s; tệp từ đường nào cũng phải qua bước kiểm như trên. Bản iPad không đổi (TrollStore tự tải theo link).

Thử OTA không cần phát hành thật: bản debug hỏi `http://127.0.0.1:8765/latest.json` (cùng định dạng GitHub API).
Dựng bản giả số hiệu cao hơn bằng `gradlew assembleDebug "-Pvc=5" "-Pvn=1.4"`, phục vụ JSON + APK từ máy tính
rồi `adb reverse tcp:8765 tcp:8765`. Tệp APK lớn nên phục vụ ngay trên TV (`toybox nc`) vì `adb reverse` qua mạng
hay cắt giữa chừng.

## Giấy phép

Mã nguồn của MTV là phần mềm tự do theo **GNU GPL phiên bản 3** — văn bản đầy đủ ở
[LICENSE](LICENSE); SPDX `GPL-3.0-only`, cũng ghi trong `linux/Cargo.toml` và metainfo của gói Linux. Ai sửa và phát hành lại app
(hay một phần mã) thì phải phát hành kèm mã nguồn theo cùng giấy phép GPL-3.0. Thành phần bên thứ ba giữ giấy phép riêng: hls.js
(`app/src/main/assets/hls*.min.js`, Apache 2.0), phông Inter (`linux/app/fonts/`, SIL OFL 1.1), GeckoView (MPL 2.0) và libmpv
(LGPL 2.1+) tải về khi dựng. Giấy phép chỉ áp dụng cho mã nguồn, không cấp quyền gì với phim, hình ảnh hay nội dung của các trang
web mà app đọc.

## Logo

Logo và banner TV vẽ bằng SVG trong `design/logo.html`. Từ 27/11/2026 dùng **Mẫu 5 «Monogram hình học»** — chữ MTV lồng trong khung lục giác
đôi, viền cam đồng (#fb923c / #ea580c) trên nền tối (khái niệm `j` trong `design/logo.html`, commit `96288f4`). Trước đó: phương án E
«Ô kính vuông bo tròn» (26/11/2026, đồng bộ với icon bản Legacy), phương án D «Đĩa kính 3D» (đĩa tròn, 17/11), phương án C (ấn triện phẳng
trên ô vuông nền tối). Sửa xong thì xuất lại toàn bộ icon bằng Chrome headless (`design/render.mjs` đã tự thêm `--no-sandbox` để chạy
được dưới quyền root):

```powershell
node design/render.mjs preview xem-truoc.png   # xem các phương án
node design/render.mjs export j                 # Android: icon, icon thích ứng (nền trong suốt), banner, logo + design/*.png
node design/render.mjs ios j                    # iPad / iPhone: AppIcon 1024 + logo trong app
node design/render.mjs mac j                    # Mac: các cỡ icon macOS
node design/render.mjs desktop j                # Windows: app.ico (tự ghép 9 cỡ) + logo.png; Linux: linux/packaging/icons
node design/render.mjs site j                   # trang giới thiệu: site/assets/logo.png + apple-touch-icon.png (repo con site/)
```

iPadOS / iOS tô đen phần trong suốt của icon trên màn hình chính (với mọi app), nên icon iPad / iPhone của Mẫu 5 vẽ trên nền tối phủ cả
khung; Android giữ logo trong vùng an toàn 66dp của icon thích ứng, Windows và Linux giữ nền trong suốt.

Đổi tên app không chỉ là đổi **tên hiển thị** (`app_name`), logo và banner mà còn đổi định danh gói `vn.mtv.tv` và repo `maptoan/MTV`.

## Cách phát video (cho người sửa code)

Trình phát nhúng của trang chỉ chạy khi nằm trong iframe của chính trang phim. `PlayerActivity` dựng trang bọc
`assets/player.html` (origin = địa chỉ tập phim), đặt trình phát vào iframe; khi WebView tải tài liệu của iframe,
app tự tải hộ và chèn `assets/player-agent.js` vào đầu. Agent nhận lệnh phát / dừng / tua qua `postMessage`
và báo trạng thái lên trang bọc; app đọc trạng thái mỗi giây để vẽ thanh thời gian, nhớ vị trí và tự chuyển tập.

Trang không có `player.php` (chế độ trang tập): WebView mở thẳng trang tập, `assets/page-focus.js` phóng iframe /
video lớn nhất ra toàn màn hình, agent chạy cả ở khung trên cùng lẫn trong iframe.

Bộ đệm (từ 1.6): yanhh3d.ee, hoathinh3d.ee, hhkungfu.ee nhúng chung trình phát streamfree.vip (JW Player 8.24 + hls.js,
một chất lượng, đoạn 10–19 s ngụy trang ảnh PNG trên CDN). JW để preload "metadata" nên ép hls.js
`maxMaxBufferLength = 1` (chỉ tải trước một đoạn). `player-agent.js` bọc `jwplayer(...).setup`, chạy `onHlsInit` của
trang rồi đặt `maxBufferLength` 120 s, bỏ qua lệnh ép < 10 s; agent báo `ahead` (giây đã tải trước) để đo.

Trang Next.js (từ 1.7, phimmoir.fun, nay phimmois.fun — `NextSite.kt`): không đọc HTML mà đọc dữ liệu trong các đoạn
`self.__next_f.push([1,"…"])` của trang (phim, đủ danh sách tập theo từng ngôn ngữ, server, link video). Server cho link
`.m3u8` (KK Phim, server HD của trang) → `PlayerActivity` dựng `assets/hls.html` (origin = địa chỉ tập) với hls.js
1.5.20 light đóng kèm (`assets/hls.light.min.js`, trả ở đường dẫn `/__chimto/hls.js`), agent nằm ngay trong trang,
bộ đệm 120 s. hls.js bỏ khối quảng cáo ~30 s chèn giữa phim (khối DISCONTINUITY mà mọi đoạn đều dạng
`/vN/<32 hex>/segment_NNNN.ts`; khối `convertvN/` là phim có chữ quảng cáo đè lên — giữ). Phụ đề rời của server HD
(WebVTT ngụy trang ảnh PNG) được bóc phần ảnh rồi gắn `<track>`. NguonC chỉ có trình phát nhúng (có Cloudflare
Turnstile — cố ý không gỡ để lấy link) → chạy qua iframe như các trang khác; agent tự bỏ qua quảng cáo JW
(`.jw-flag-ads`, nút bỏ qua) và chọn "Xem lại từ đầu" ở hộp thoại xem tiếp của trình phát (app tự tua tới chỗ cũ).
Test: `.\gradlew.bat :app:testDebugUnitTest --tests vn.mtv.tv.NextSiteTest`.

Proxy (từ 1.8.0 — `AppProxy.kt`, `Socks5.kt`): WebView (Chromium) không đăng nhập được SOCKS5 có mật khẩu và luôn
để proxy phân giải tên miền, nên app mở cổng SOCKS5 nội bộ `Socks5Bridge` (chỉ nghe 127.0.0.1, không mật khẩu). WebView
(androidx.webkit `ProxyController`, bản 1.14 — bản cuối còn chạy Android 5) và `Http.kt` đều đi qua cổng này; cổng nội
bộ đăng nhập proxy thật (RFC 1929), gửi tên miền (DNS của proxy) hoặc tự phân giải rồi gửi IP (DNS của thiết bị), ở chế
độ "chỉ trang phim" cho đích khác đi thẳng. Đổi cài đặt → mở cổng mới, đóng kết nối cũ (kết nối keep-alive không giữ
cài đặt cũ). Điểm server khi video đi qua proxy chấm riêng (`<trang>·proxy`). Test:
`.\gradlew.bat :app:testDebugUnitTest --tests vn.mtv.tv.Socks5BridgeTest` (proxy SOCKS5 giả trong test).

Điểm IMDb (từ 2.15 — `ImdbTop.kt` / `.swift` / `.cs`): `Imdb.of` đọc `imdb.vote_average` / `vote_count` của KKPhim (≥ 100
lượt), `Film.imdb` / `FeedItem.imdb` (bộ nhớ đệm trang chủ: "is" / "iv"); `ImdbTop.page` (nhóm: đường dẫn API kiểu KKPhim,
số trang × 64 phim, số lượt tối thiểu), `forList` (danh mục, 5 trang), `rank` (WR = v/(v+m)·R + m/(v+m)·C, m = 5 × số lượt
tối thiểu), lưu `imdb_top.json` 12 giờ; `canRank` = danh sách API kkphim / phimapi. Test: `ImdbTopTest` / `ImdbTopTests`.

Shadowsocks (từ 2.13 — `Shadowsocks.kt` / `.swift` / `.cs`): cổng nội bộ có thêm `RouteConfig.ss` / `Socks5Bridge(ss:)` /
`Net.Ss`; kết nối tới đích là `Upstream` (ổ cắm + luồng đã mã hoá `SsOutput` / `SsInput`, `SsConnection`, `SsStream`).
SS 2022 (SIP022): khoá phiên = BLAKE3 derive_key("shadowsocks 2022 session subkey", PSK + salt), phần đầu cố định + phần đầu
đổi cỡ (địa chỉ SOCKS, đệm, dữ liệu đầu), nonce 12 byte little-endian; máy chủ nhiều người dùng (3X-UI luôn vậy) cần phần nhận
dạng EIH: AES-ECB(derive_key("shadowsocks 2022 identity subkey", khoá-máy-chủ + salt), BLAKE3(khoá-người-dùng)[0..16]). Kiểu cũ
(SIP004): EVP_BytesToKey + HKDF-SHA1("ss-subkey"), chunk tối đa 0x3FFF. Phần đầu gửi cùng dữ liệu đầu tiên của bên gọi trong
một lần ghi (bên gọi im 0,3 s thì gửi kèm đệm); qua Shadowsocks không chia nhỏ gói bắt tay. BLAKE3 tự viết (≤ 1024 byte vào,
≤ 32 byte ra), kiểm bằng bộ số chuẩn. Prefs: `proxy_kind` (socks5 / ss), `ss_host`, `ss_port`, `ss_method`, khoá `ss_key_enc`
(Keystore) / Keychain `ss_key` / `ss_key_dpapi`. Test: `ShadowsocksTest` (máy chủ thử viết theo đặc tả); thử máy chủ thật:
đặt biến `SS_TEST_LINK="ss://… ss://…"` rồi chạy `SsInteropTest` (Gradle cần `--rerun`) / `RealServerWhenGiven` (Windows) —
không đưa link thật vào code. Nút Kiểm tra đọc trả lời theo Content-Length (Xray giữ kết nối thêm 1 giây sau khi trang đóng).
Bản debug TV: `/settext?id=proxyHost&t=<link>`, `/click?id=btnProxyTest`, `/speed`, `/latency`, `/cryptobench`, `/ssstats`; iPad:
`POST /proxy?ss=<link>&on=1&apply=1&check=1`.

Vượt chặn nhà mạng (từ 2.1 — `Socks5Bridge.writeHello` trong `Socks5.kt` / `Socks5.swift`): `RouteConfig.split` →
cổng nội bộ chạy cả khi không có proxy / DoH; gói đầu tiên bên gọi gửi lên (bắt đầu `16 03` = TLS handshake) được ghi
thành: byte đầu, đoạn tới tên trang, tên trang từng 2 byte (tìm không phân biệt hoa / thường), phần còn lại — mỗi lần ghi
một gói nhờ `tcpNoDelay`; qua proxy thì chờ 40 ms sau byte đầu. Đo bằng bộ chuyển tiếp thử trên máy tính (`curl
--connect-to`): gửi nguyên / cắt 2–3 mẩu lớn → bị chặn, tách byte đầu (không cần chờ) hoặc mẩu 2 byte → lọt. Mức 2 (từ
2.3 — `RouteConfig.disorder` / `Socks5Bridge(disorder:)`, khoá `unblock_level`): đặt `IP_TTL` và `IPV6_UNICAST_HOPS` = 1,
ghi byte đầu, trả lại (TV: -1 = mặc định Linux, `TcpTtl.kt`; iPad: giá trị cũ đọc bằng `getsockopt`). TV lấy fd bằng
`(socket.inputStream as FileInputStream).fd` — **không** dùng `ParcelFileDescriptor.fromSocket(...)` rồi đóng: Android 9 không
nhân bản fd, đóng là đóng luôn socket; Android 5–6 dùng `Socket.getFileDescriptor$` (reflection). Đo: tcpdump trên TV box
(bản userdebug, `adb root`) thấy byte đầu ttl 1 → phần sau ttl 64 → máy kia báo thiếu → byte đầu gửi lại ttl 64 sau ~11 ms;
cổng đo trên máy tính (khác lớp mạng, qua router): mức 1 đọc được 1 byte trước, mức 2 đọc cả gói một lần sau 22–36 ms. Trang đổi
tên miền hẳn: `MOVED_HOSTS` / `movedHosts` + `migrateMovedHosts()` (đổi tên cũ → mới trong mọi khoá và giá trị đã lưu,
khoá tên mới đã có thì giữ); `home.movedTo` gọi `Prefs.replaceSite`. Test: `ProfilesTest`, iPad `Socks5Tests`,
`MovedHostsTests`.

Đồng bộ trong nhà (từ 2.2 / iPad 1.3 — TV `Sync.kt` (dữ liệu + gộp), `SyncNet.kt` (cổng, NSD, máy khách), `SyncUi.kt`; iPad
`Core/SyncData.swift`, `UI/SyncService.swift`, `UI/SyncView.swift`): HTTP/1.1 trên TCP thô (không qua proxy của app), cổng
8791 (bản debug / bản thử 8792 để cài song song), quảng bá `_conbangtv._tcp` (NSD / Bonjour, TXT `id`, `p`). `GET /hello`;
`POST /pair` {device, name, platform, code} → khoá chung `token`; `POST /sync` thân = toàn bộ dữ liệu (SyncPayload, JSON
giống hệt hai bên), ký `X-Device` / `X-Time` / `X-Sig` = HMAC-SHA256(token, "time\nthân") (lệch ≤ 10 phút), máy nhận gộp
rồi trả bản đã gộp (cũng ký), máy gửi gộp nốt. Mọi yêu cầu gửi `X-Port` → máy nhận nhớ địa chỉ + cổng để gọi lại (khác lớp
mạng mDNS không qua được); địa chỉ IPv6 cục bộ giữ `%en0`. Gộp: lịch sử theo lúc xem, chỗ xem theo lúc lưu (`pos_time` /
`Position.t`), theo dõi lấy số tập lớn hơn; "bia mộ" `hist_del`, `follow_del` (riêng người xem), `sites_add` / `sites_del`
(cả máy), tối đa 300. Máy đã ghép: `sync_peers`; mã máy `device_id`. Test: `.\gradlew.bat :app:testDebugUnitTest --tests
vn.mtv.tv.SyncTest` (cùng ca với iPad `SyncMergeTests`).

hoathinh3d.pw (11/2026): các trang Phim Lẻ / Đang Chiếu / Hoàn Thành / Đánh Giá Cao chỉ có khung trống, phim nạp bằng
`/wp-json/halim/v1/{movies|ongoing|completed|top-rated}?page=N&per_page=20` (Phim Lẻ thêm `sortby`); Lịch Chiếu
`/wp-json/movie-schedule/v1/daily?day=thu-hai…` (`early_movies` + `regular_movies`); Top 10 là thẻ `a.t10-card` trong HTML.
`Site.HalimApi` (TV / iPad) đọc `API_URL` trong mã JS của trang. Test `HalimApiTest` / `HalimApiTests`.

Giới hạn giờ xem (từ 2.1 — `WatchLimit.kt` / `WatchLimit.swift`, giao diện TV `ProfileUi.limits` / `grant`, iPad
`LimitViews.swift`): khoá riêng từng người xem `limit_min`, `bedtime`, `watch_day`, `watch_sec`, `watch_extra`,
`unblock_until`; mã phụ huynh `parent_pin` (băm SHA-256). Trình phát gọi `WatchLimit.tick` mỗi lần đọc trạng thái (phim
chạy, không chờ tải; bỏ khoảng hở > 3 s), ghi xuống mỗi 30 s và khi rời trình phát / đổi người. Cho xem thêm: hết phút →
cộng `watch_extra`; giờ đi ngủ → `unblock_until`. Test: `.\gradlew.bat :app:testDebugUnitTest --tests
vn.mtv.tv.WatchLimitTest`, iPad `WatchLimitTests`.

Riêng tư (từ 1.8.1 — `Privacy.kt`, `BrowsingData.kt`): User-Agent rút gọn lấy số bản chính Chrome từ UA của WebView
(lưu ở `Prefs.userAgent` để `Http.kt` dùng ngay khi mở app), áp cho mọi WebView kèm `UserAgentMetadata` (brand
"Chromium", model rỗng) và danh sách origin trống cho `X-Requested-With`; `PlayerActivity.fetchWithAgent` bỏ header đó
khi giá trị là tên gói. `BrowsingData.clear` gom `WebStorage.deleteAllData`, xoá cache qua một WebView tạm,
`WebViewDatabase.clearHttpAuthUsernamePassword` và `CookieManager.removeAllCookies` (`Http.kt` không có kho cookie
riêng). Test: `.\gradlew.bat :app:testDebugUnitTest --tests vn.mtv.tv.PrivacyTest`.

Từ 1.8.2: `AutoClear.kt` đếm Activity đang hiện (ActivityLifecycleCallbacks) — về 0 là rời app → xoá nếu không còn
`PlayerActivity` / `WebActivity` sống và `Prefs.webDirty` (WebView đã chạy từ lần xoá trước); tiến trình mới thì thử
xoá sau 1,5 s. Chỗ đang xem lưu kèm phim của tập (`pos_film`) để xoá một phim khỏi lịch sử xoá được mọi tập của nó
(vị trí lưu trước 1.8.2 chỉ xoá được tập cuối). Sao lưu: `allowBackup="false"` + `res/xml/data_extraction_rules.xml`
(Android 12+); `android.webkit.WebView.MetricsOptOut` trong manifest.

Từ 1.9: `Follows.kt` kiểm phim theo dõi trên một luồng (`inBackground`, không gắn màn hình), lần lượt `Site.detail`
từng phim; `Prefs.follows` lưu `count` (số tập lần kiểm gần nhất, theo bản nhiều tập nhất) và `seen` (số tập lúc mở phim
lần cuối). Mốc nhạc mở đầu: `intro@<phim>` = "đầu,hết" (giây). Trình phát gắn số lần nạp trang (`window.__chimtoLoad`,
`pageLoad`) vào trang phát và bỏ trạng thái của trang cũ; `resumePending` giữ chỗ xem dở cho tới khi trình phát tua
xong (TV chậm có khi mất hàng chục giây) — lưu vị trí / đổi server / đổi bản trong lúc đó dùng chỗ cũ.

Trang API (từ 2.5 — `ApiSite.kt` / `ApiSite.swift`): trang trắng của ứng dụng JS (`#root` rỗng) → dò
`/api/movies/newest` một lần mỗi trang (mephim.ddns.net có sẵn). Địa chỉ trong app theo đường dẫn của trang: phim
`/phim/<slug>`, tập `/phim/<slug>/<tập>?sv=<thứ tự bản>` (Vietsub / Thuyết Minh trùng tên tập); danh sách = địa chỉ API.
Tập: `EpisodeSource(next = true)` với `links` sẵn (`m3u8`, `embed`) → `NextSite.video` trả luôn, không tải thêm.
Dự phòng: `ApiSite.fallback` đổi `/api/movies/newest|category|the-loai|quoc-gia|search|detail` sang `phimapi.com/v1/api/…`.
Trang KKPhim (từ 2.6, `ApiSite.KK_HOST`): không có `/api/movies` riêng — `ApiSite.get` gọi luôn `fallback` (phimapi.com);
địa chỉ phim / tập trong app vẫn theo `www.kkphim.com`. Thêm một lần cho người đã cài qua khoá `preset_added@<trang>`.

Nguồn mới (từ 2.7, cùng tên hàm ở 3 bản): `NguonC.kt` (trang NguonC + server dự phòng `nc-…`), `Stremio.kt` (CLB Phim Xưa
qua add-on k-20: phim `/clbpx/<slug>`, tập `/clbpx/<slug>/<mã tập>`, phim lẻ `…/full`; chỉ trả dữ liệu cho User-Agent kiểu
trình duyệt), VSMOV trong `ApiSite` (`VS_HOST`: `/api/danh-sach|the-loai|quoc-gia|tim-kiem|phim/…`, phân trang ở gốc; `vsHlsFrom`
đọc `signedMasterUrl` hoặc `baseUrl` + `videoHash` trong trang trình phát). `ApiSite` chuyển việc cho `NguonC` / `Stremio` theo tên
miền nên `Site` / menu không phải sửa. `Video.file` = tệp MP4 → `hls.html` phát thẳng bằng `<video src>`; `hls.html` có `fLoader`
bỏ phần ảnh PNG đứng trước dữ liệu MPEG-TS (VSMOV). `KkPhim.combineAll` chạy mọi nguồn dự phòng song song (`KkPhim.isBackup`:
`kk-…` / `nc-…`).

Trang chủ tổng hợp (từ 2.8 — `Feed.kt` / `HomeFeed.kt`, iPad `Feed.swift` / `HomeFeed.swift`, Windows `Feed.cs` /
`HomeFeed.cs`, cùng tên hàm): `HomeFeed.plan` chọn danh sách cần tải theo lịch sử người xem (`taste`: thể loại / nước / loại phim
đã xem, tra KKPhim theo tên qua `FilmTags`); `Feed.load` tải song song (mỗi nguồn 6 s, tổng 15 s; bản lưu trong `feed/`, sức
khoẻ nguồn trong khoá `feed_health`); `Feed.merge` gộp theo tên chuẩn hoá (`KkPhim.norm`) + năm lệch ≤ 1, cùng địa chỉ là một
phim; `HomeFeed.buildRows` dựng các hàng; `HomeFeed.late` lấy nguồn về muộn; `saveLast` / `last` lưu trang chủ lần trước. Khoá
riêng từng người: `home_mix`, `home_rows`, `home_custom`, `seen_eps`, `kids`, `watch_langs`. Các hàng (từ 2.9): `home_rows` là
danh sách id hàng theo thứ tự (`"id"` bật, `"-id"` tắt; id trong `HomeFeed.ROWS` hoặc `custom-<id>`), `home_custom` là các hàng
tự thêm (`CustomRow`: chủ đề `topic` hoặc `type` / `country` / `genre` / `lang`; khoá cũ `home_topics` tự đọc thành hàng chủ đề).
`HomeFeed.mergeRows` ghép thứ tự đã lưu với `rowDefaults` (bỏ id lạ / trùng, hàng mới chèn sau hàng đứng trước nó trong thứ tự
mặc định); `plan` bỏ hàng tắt; `arrange` lọc + xếp theo `FeedRow.slot` (lưu cùng trang chủ lần trước, khoá `"s"`); `customReq`
dựng địa chỉ lọc KKPhim (`/api/movies/category/<loại>?country=&category=&sort_lang=`) hoặc VSMOV. Đổi các hàng thì so chữ ký
`home_rows` + `home_custom` + `home_src_off` để tải lại trang chủ. Nguồn (từ 2.10): `home_src_off` = id nguồn đã tắt (`kk`,
`nc`, `vs`, `k20`, `web`); `HomeFeed.sources()` = `withoutOff(allSources(), …)` (tắt hết thì coi như bật hết). Sửa nhanh: `arrangeSlots`
cho loại hàng của hàng đang hiện, `moveShown` chuyển qua hàng đang hiện kề nó, `hide`, `saveRows` (TV `HomeRowsUi.rowMenu`, iPad
`RowMenuItems` + `AppModel.rowInfo` / `hideRow` / `moveRow`, Windows `HomePage.RowMenu`). Dải trên TV: `StripList` (◄ ở đầu dải ra
được menu ngoài lưới; không vệt cuộn quá; vẽ lại khung lưới sau hiệu ứng phóng to ô), `ensureStripFocus` chọn lại ô sau Back;
Windows `Ui.Strip` / `StripScroller` + `KeyNav` (◄ ► trong dải, ▲ ▼ chỉ ô đang thấy). Bản thử iPad: `/row?id=&do=info|hide|up|
down|rows|sources`. Bản gỡ lỗi giả một nguồn lỗi bằng tệp
`feed_fail_<tên miền>` (TV: thư mục `files` của app; Windows: thư mục dữ liệu). Trên TV box: không lập kế hoạch / đọc JSON
trên luồng chính, luồng tải ưu tiên 4 (mức «background» làm API chậm quá 6 s). Màn hẹp (từ 2.8.1 / iPad 1.8.1 — Android
`Screen.narrow`, iOS lưới < 500 pt): mỗi hàng là `StripRow` (Android: `RecyclerView` ngang `StripList` lồng trong lưới, ◄ / ►
không thoát ra ngoài dải; chọn lại ô trong dải qua `FilmGridAdapter.stripFocus`) / `GridSection.strip` (iOS; `KeyNav.move(…,
strips:)` coi dải là một dòng); tiêu đề hàng có «Xem thêm ›» (`HeaderRow.more`). Bản thử iPad / iPhone: `/scroll?dir=end&y=…`
cuộn dải ngang ở độ cao y.

Server dự phòng KKPhim (từ 2.6 — `KkPhim.kt` / `KkPhim.swift` / `KkPhim.cs`, cùng tên hàm): `KkPhim.source` chạy song song
trang tập và tìm KKPhim (`combine`: trang xong thì chờ KKPhim tới 6 s tính từ lúc bắt đầu, trang lỗi thì tới 15 s). Tìm
phim: slug của trang trước (chỉ nhận loại `hoathinh`), không khớp thì `tim-kiem` theo tên; tên phải trùng sau khi bỏ dấu,
"Phần / Season / SS N" → "N", tính cả tên trong ngoặc. Tập khớp theo số. Loại server `kk-vs` / `kk-tm` (điểm server
và server quen lưu theo tên này); trang mở thẳng trang tập có server giả `page` («Trình phát của trang»). Bỏ qua trang
đã có sẵn nguồn KKPhim (mephim, phimmoi, KKPhim). Khoá `kk_backup` (mặc định bật).

Điện thoại (từ 2.4 — `Phone.kt`): `Screen.isTv` (chế độ TV hoặc leanback) giữ `sensorLandscape` của manifest, máy khác
`BaseActivity.onCreate` đặt `SCREEN_ORIENTATION_FULL_USER` (trừ trình phát). Các màn khai báo `configChanges` nên xoay
không dựng lại màn: `onConfigurationChanged` gọi `applyLayout()` (Main: chuyển `side` giữa hàng ngang và ngăn kéo nổi trên
`mainFrame`, số cột lưới; Detail: chuyển hàng nút `btnScroll` giữa cột chữ và dưới poster; Settings: ô proxy dọc / ngang,
nút 2 dòng). `FlowRow` = hàng tự xuống dòng (hàng nút Cài đặt, ô người xem). `BaseActivity.fitSystemBars` đệm
`android:id/content` theo khoảng thanh hệ thống + tai thỏ (Android 15 bắt app vẽ tràn màn; máy cũ / TV thì bằng 0).
Khung «Ai đang xem?» nhận chạm (`isClickable`) nhưng phải `isFocusable = false` — Android 8+ tự cho khung nhận chạm nhận
tiêu điểm, giành mất tiêu điểm của remote.

Cảm ứng (từ 1.9.3 — `TouchUi.kt`): mọi màn hình kế thừa `BaseActivity` (ESC = Back, nút "‹ Quay lại" khi
`TouchUi.active` — lần cuối là chạm / chuột). Bấm phím thì thôi chế độ cảm ứng; riêng phím điều hướng đầu tiên sau khi
chạm bị Android dùng để rời chế độ chạm (không tới `dispatchKeyEvent`) nên nghe thêm `OnTouchModeChangeListener`, và
app không tự rời chế độ chạm khi đang dùng cảm ứng (`focusForRemote` thay `requestFocusFromTouch`). Trình phát: lớp
`touchLayer` phủ lên WebView (GestureDetector: chạm hiện thanh ngay lúc nhấc tay, chạm đúp tua) + `touchBar`; thanh ẩn
bằng `INVISIBLE` (không `GONE`) để luôn được xếp chỗ — vừa hiện là chạm trúng nút. Thử bằng `adb shell input tap /
swipe` (chạm thật) — trên TX3 lúc đang phát mỗi lệnh `input` mất tới ~6 giây, lâu hơn thời gian thanh tự ẩn: chạy hai
lệnh chồng nhau (`input tap … & sleep 2; input tap …`) hoặc thử lúc phim đang dừng.

Người xem (từ 2.0 — `Prefs.kt` / `Prefs.swift`, giao diện TV `ProfileUi.kt`, iPad `ProfileViews.swift`): người đầu tiên
(id rỗng, "Cả nhà") dùng đúng các khoá cũ — cài đè / hạ bản không mất dữ liệu; người thêm sau dùng khoá `<khoá>#<id>`
(`history`, `positions`, `pos_film` (iPad: `positions_v2`), `follows`, `last_follow_check`, `private_mode`, `base_url`,
`seek_step`, `auto_next`, `video_fill`, `server_type@<trang>`, `server_label@<trang>`). Danh sách người ở khoá `profiles`
(JSON: id, tên, màu, mã băm SHA-256 của PIN), người đang dùng ở `profile`. Xoá người = xoá mọi khoá riêng của người đó.
`AppUse` (TV) đếm màn hình đang hiện của cả app để biết quay lại sau ≥ 30 phút. Test:
`.\gradlew.bat :app:testDebugUnitTest --tests vn.mtv.tv.ProfilesTest` (SharedPreferences giả), iPad `ProfilesTests`.

Thu nhỏ phim (từ 2.0): `PlayerActivity` là trình phát duy nhất (`singleTask`) chạy trong task riêng (`taskAffinity=".player"`)
— thu nhỏ thì task chính của app hiện lại. `PlayerActivity.pipSupported` xét giống `ActivityManager.supportsMultiWindow`:
có `FEATURE_PICTURE_IN_PICTURE`, không phải máy ít RAM, `config_supportsMultiWindow` (TX3 có cờ `ro.config.low_ram` nên
Android báo "Device doesn't support picture-in-picture mode"). Có thì `enterPictureInPictureMode` (nút `RemoteAction` qua
broadcast nội bộ, `onUserLeaveHint` = bấm Home; `onPause` không dừng phim khi đang PiP; đóng cửa sổ nhỏ → `onStop` →
`finish`). Không có thì cửa sổ nhỏ trong app (`MiniPlayer.kt`): `moveTaskToBack`, WebView của trình phát chuyển sang nổi ở
góc màn đang mở (`BaseActivity.onResume` → `MiniPlayer.attach`), trình phát vẫn đọc trạng thái mỗi giây; rời hẳn app
(`AppUse`) thì dừng; quay lại app lúc trình phát toàn màn hình nằm ở nền thì đưa nó ra lại (`showHidden`). Agent báo thêm
`vw` / `vh` (tỉ lệ cửa sổ PiP). Bản iPad: `webkitSetPresentationMode('picture-in-picture')` gọi thẳng trong khung có video
bằng `evaluateJavaScript` của app (WebKit tính là "người dùng vừa bấm"; qua `postMessage` thì mất) — `window.__chimtoHere`
trong `player-agent.js`; vào PiP lúc đang dùng app thì đóng màn trình phát nhưng giữ trình phát (`PlayerModel.detachedModel`).
Thử trên TX3: launcher TiviKit mở app bằng intent `cmp=` không kèm action — mở lại bằng `am start -n …`, không dùng
`-a MAIN -c LEANBACK_LAUNCHER` (thành hai màn chính).

Từ 1.9.1: chỗ bắt đầu báo trước (`startHint` = chỗ xem dở, hoặc hết nhạc mở đầu khi nhạc nằm ngay đầu tập) được chèn
vào agent (`window.__chimtoStart`) và `hls.html` (`startPosition`). JW Player của streamfree bỏ qua `starttime` và tự gọi
`hls.startLoad(0)` → agent bọc `startLoad` của hls.js: lần đầu không có vị trí thì bắt đầu ở chỗ báo trước. Đo trên
TX3 (yanhh3d): trang tập ~1 s, link trình phát ~1,2 s, còn ~10 s là trình phát streamfree khởi động (~4–6 s chạy JS
trên TV) và đoạn video đầu tiên (6,6 s trên CDN). Bản debug ghi mốc vào logcat `ChimToOpen`. Tốc độ / khung hình:
lệnh `rate` / `fit` cho agent, agent đặt lại mỗi giây. DNS mã hoá: `Doh.kt` (từ 2.11: gói DNS chuẩn RFC 8484 POST / RFC 7858
qua TLS tới IP cố định của máy chủ, kiểm chứng chỉ theo tên; chuỗi `Doh.chain(id)`, nhớ theo TTL 30 giây – 10 phút, chỉ IPv4, gộp
các lần hỏi trùng); cổng nội bộ chạy cả khi không có proxy (`RouteConfig(socks, dns, split, disorder)`, `Socks5Bridge.dns`); bản
debug ghi tên miền đã hỏi + máy chủ trả lời vào logcat `ChimToDoh` (cũng là cách đo trang gọi tới những đâu), `/dohfail?labels=`
giả máy chủ bị chặn, `/dnsblock?hosts=` giả DNS máy trả 0.0.0.0. Từ 2.11.1: `Server.steer` (NextDNS) — `ipsFor` = máy chủ gần nhất
(`nextPops`: hỏi chính NextDNS tên `dns.nextdns.io` qua anycast, không được thì DNS máy; nhớ 6 giờ) rồi anycast; nhóm kết nối
nghỉ theo máy chủ + IP (tối đa 4, bỏ sau 90 giây — đo: NextDNS / Cloudflare DoH / Google DoH giữ ≥ 100 giây, Cloudflare
DoT đóng < 20 giây, Google DoT ~45–70 giây), DoH đọc đúng một trả lời HTTP/1.1 (`DohHttp.read`: Content-Length / chunked).
Nhật ký bản debug / thử ghi máy chủ, IP và thời gian mỗi lần hỏi. Phim liên quan (từ 2.12): `Related.kt` / `.swift` / `.cs` (searchName,
base, part, sameSeries, pickSeries — bỏ trùng theo tên đầy đủ, không theo số phần —, pickSimilar, load) +
`HomeFeed.relatedList`; TV nối vào lưới tập bằng `ConcatAdapter` (`DetailActivity`), bản debug `/detail?url=&title=` mở
thẳng trang phim. iPad / iPhone: `PosterImage` (ảnh bìa `scaledToFill`) phải nằm trong `Color.clear` +
`.clipped()` + `.allowsHitTesting(false)`, thẻ có `.contentShape(Rectangle())` — `clipShape` / `clipped` chỉ cắt khi vẽ,
phần ảnh thừa vẫn nhận chạm (từng làm chạm thẻ VSMOV trúng thẻ bên cạnh, sửa ở 1.12.1). **Mã hồ sơ NextDNS không có trong git:** tệp `keys/nextdns.txt`
(TV: `BuildConfig.NEXTDNS_ID`; Windows: EmbeddedResource `nextdns.txt`), iPad: secret `NEXTDNS_ID` của repo → Info.plist
`CBNextDnsId` lúc CI dựng. Không có mã thì chuỗi bỏ NextDNS. Khoá cài đặt `doh` = `AUTO` / `OFF`, `net_defaults_v1` (bật một lần). Mật khẩu proxy: `Secret.kt` (AES-GCM, khoá trong
AndroidKeyStore).

Bản Windows (`windows/ConBangTV`): `Core/` chuyển từ bản iPad (Site, NextSite, ApiSite, Prefs — cùng tên hàm, cùng bộ
chọn CSS, cùng tên khoá lưu, JSON kiểu camelCase); đọc HTML bằng AngleSharp, `JsonScan` như iPad. Trình phát là WebView2
(Chromium, như WebView Android) dùng nguyên các tệp JS / HTML của bản Android (nhúng vào exe): trang bọc (`player.html` /
`hls.html`) được **trả lời tại chính địa chỉ trang tập** qua `WebResourceRequested` (giống `loadDataWithBaseURL` — trình
phát nhúng thấy Referer của trang phim); agent chèn vào mọi khung bằng `AddScriptToExecuteOnDocumentCreated` (kèm
`__chimtoStart` / `__chimtoLoad`); `/__chimto/hls.js` trả từ tài nguyên; chặn quảng cáo bằng bộ lọc yêu cầu theo tên
miền, chặn cửa sổ mới và điều hướng cả trang do trang tự gây ra. Thanh điều khiển nằm ở một cửa sổ phủ trong suốt
(`Player/PlayerOverlay`) vì WPF không vẽ đè lên cửa sổ của WebView2; WebView2 không bao giờ giữ phím. Ảnh bìa WebP giải mã
bằng SkiaSharp. Vượt chặn nhà mạng: kết nối của HttpClient (`ConnectCallback`) tách gói bắt tay (`Core/Unblock.cs`, cùng
cách tách với `writeHello` của TV). Mức 2 từ 1.13 khác bản TV: `HelloChunks` cho byte 0 (`Socket.Ttl = 1`), byte 1–3 mỗi byte
một gói, rồi điểm chờ `Hold` — `WaitAcked` hỏi `SIO_TCP_INFO` (trường `BytesInFlight`, Windows 10 1703 trở lên) tới khi trang xác
nhận hết, tối đa 1,5 giây, rồi mới gửi tên trang; không hỏi được trạng thái TCP thì gửi như mức 1. Lý do: Windows gửi lại mọi byte
chưa xác nhận trong một gói — **đừng** gửi tên trang trước khi byte đầu được xác nhận. Xem gói gửi lại của một hệ điều hành: gửi
nhịp mức 2 từ máy đó tới một cổng TCP trên TV box (cách một router) rồi `tcpdump` ở TV box. Từ 1.2 trình phát **luôn** đi qua cổng SOCKS5
nội bộ 127.0.0.1 (`Core/Net.cs`, `--proxy-server=socks5://…`, như cầu nối của TV) — proxy SOCKS5 thật (RFC 1929) và vượt chặn
dùng chung đường này, đổi cài đặt là có hiệu lực ngay (`Net.SettingsChanged` đóng mọi kết nối cũ, cả của HttpClient); mật
khẩu proxy mã hoá DPAPI (`Core/Secret.cs`). Đồng bộ trong nhà: `Core/SyncData.cs` + `Core/SyncService.cs` (cùng giao thức /
JSON / HMAC, cổng 8791 — bản Debug 8792; tìm máy bằng câu hỏi mDNS kiểu legacy unicast, quảng bá bằng `DnsServiceRegister`).
Người xem / giới hạn giờ: `Prefs.cs` (khoá `…#<id>`, mã PIN băm như TV / iPad), `WatchLimit.cs`. Cửa sổ phim nhỏ: điều khiển
WebView2 được chuyển sang `Player/MiniWindow` (WPF WebView2 tự đổi cửa sổ cha, phim không dừng / không tải lại).

Bản iPad (`ios/ConBangTV/Sources`): `Core/` chuyển gần như từng dòng từ Kotlin (Site, NextSite, Prefs, PlayStats,
Follows, AdBlock — giữ cùng tên hàm / bộ chọn CSS, sửa bộ đọc trang thì sửa cả hai bên); dữ liệu Next.js đọc bằng
`JSONScan` (bóc một giá trị JSON tại chỗ, thay JSONTokener). Trình phát dùng nguyên `player.html` / `player-agent.js` /
`hls.html` / `hls.light.min.js` / `page-focus.js`: trang bọc nạp bằng `loadHTMLString` với baseURL = địa chỉ tập; agent
chèn vào **mọi khung** (kể cả iframe khác tên miền) bằng `WKUserScript` thay cho việc chặn yêu cầu như Android; hls.js
chèn ở khung trên cùng (bỏ thẻ `/__chimto/hls.js`). WKWebView trên iPad có MediaSource nên hls.js chạy. Khác Android:
JW Player trên Safari không tự tải trước video → app tự gửi lệnh phát khi trình phát đứng chờ chưa có dữ liệu; JW giữ khung
16:9 → `WebSetup.fillCss` phóng `.jwplayer` kín iframe, nền trang nhúng đen (màn iPad ≈ 4:3). Chặn quảng cáo bằng
`WKContentRuleList`. Test lõi: `CoreTests` (macOS, chạy trên CI).

iPad từ 1.2: proxy / vượt chặn dùng cổng SOCKS5 nội bộ viết lại bằng Swift (`Core/Socks5.swift`, socket POSIX + mỗi kết
nối một luồng, `SO_NOSIGPIPE`); URLSession đi qua cổng bằng `connectionProxyDictionary` (khoá SOCKS); WKWebView trên
iPadOS 15–16 qua API ẩn của WebKit (`Player/WebKitSPI.m`: `_WKWebsiteDataStoreConfiguration initNonPersistentConfiguration`
+ `setProxyConfiguration:` + `-[WKWebsiteDataStore _initWithConfiguration:]` — kho dữ liệu không lưu xuống máy, app cài
bằng TrollStore nên dùng được), iPadOS 17+ dùng `proxyConfigurations` công khai. Đo trên iPad thật: trang nhúng, đoạn
video HLS (CDN TikTok) và video KK đều đi qua cổng. Màn hình khoá: agent đặt `navigator.mediaSession` (WebKit tự đưa lên
màn hình khoá / AirPods) — tên phim do app gửi bằng lệnh `meta`, tập trước / sau báo ngược qua trạng thái (`rs` / `rc`).
Cử chỉ: `TouchCatcher` trong `PlayerView.swift`; âm lượng qua thanh trượt của `MPVolumeView` gần như trong suốt.

iPad / iPhone từ 1.3: IPA chung (`TARGETED_DEVICE_FAMILY` 1,2); `PlayerController.supportedInterfaceOrientations` = ngang
trên iPhone. Cỡ chữ: mọi chữ dùng `.appFont(cỡ, đậm)` (theo dõi `TextScale`, `Prefs.textScale`) + `.appDynamicType()` cho
điều khiển hệ thống. Bàn phím: nút ẩn mang `.keyboardShortcut` (`MainShortcuts`, `GridShortcuts`, `DetailShortcuts` — tắt lúc
đang gõ ô nhập), di chuyển trên lưới chia nhóm `Core/KeyNav.swift` (test `KeyNavTests`); trình phát `UIKeyCommand` có tên
(bảng phím tắt khi giữ ⌘), `UIHoverGestureRecognizer` / `UIPointerInteraction` / pan chỉ nhận sự kiện cuộn. Widget: phần
mở rộng `Widget/` (WidgetKit, `ConBangWidget.appex`), dữ liệu dùng chung `Shared/WidgetFeedData.swift`; app ghi
`Widget/feed.json` + `posters/*.jpg` trong App Group `group.vn.mtv.tv` (bản thử `.debug`) — `UI/WidgetFeed.swift` — rồi
`WidgetCenter.reloadAllTimelines`; chạm mở `conbangtv://play?p=<người xem>&film=…&ep=…` (bản thử `conbangtv-thu://`).
`ios/scripts/package.sh` ký app + widget bằng `ldid` kèm App Group và đúng các quyền TrollStore tự thêm cho app không khai
báo quyền (`application-identifier` / `keychain-access-groups` `TROLLTROLL.*`) — thiếu thì mất mật khẩu proxy trong Keychain
của bản cũ. Cổng gỡ lỗi bản thử thêm `/orient`, `/textscale`, `/widget`, `/sync`.

Chấm điểm server (`PlayStats.kt`): agent báo thêm số khung hình rớt; `PlaySession` đếm từ trạng thái mỗi giây (đang
phát mà trình phát chờ tải = giật; chờ tải ngay sau lệnh tua thì không tính), lưu 8 lần xem gần nhất theo trang + server
trong `Prefs.playStats`. Cách chọn / gợi ý server (cùng ngôn ngữ, không nét hơn khi chưa thử; server quen mà "hay
lỗi" thì lúc mở tập sang server cùng ngôn ngữ còn phát được) có test riêng:
`.\gradlew.bat :app:testDebugUnitTest --tests vn.mtv.tv.PlayStatsTest`.

Bộ đọc trang nằm ở `Site.kt`. Kiểm tra nó trên HTML thật đã tải về (không cần TV):

```powershell
$env:CHIMTO_FIXTURES = "<thư mục chứa fixtures.txt và các tệp .html>"
.\gradlew.bat :app:testReleaseUnitTest --tests vn.mtv.tv.SiteProbeTest --rerun
```
