# MTV webapp — vận hành

Webapp MTV (Cách A) chạy trên máy Oracle nhỏ `app-server-small`, chỉ truy cập qua Tailscale.
Máy chủ chỉ duyệt/tìm/lấy link + proxy metadata `.m3u8`/`.vtt` (token, tối đa 2 MB);
segment video đi thẳng từ CDN nguồn về trình duyệt, không relay qua Oracle.

## Truy cập (máy phải đăng nhập cùng tailnet)

- HTTP: `http://100.74.146.4:8080` (hoặc `http://oracle-us-exit:8080`)
- HTTPS: `https://oracle-us-exit.tail69e5d0.ts.net:8443` (`tailscale serve` → `127.0.0.1:8080`)

## Service

```bash
sudo systemctl status mtv-web
sudo systemctl restart mtv-web
sudo systemctl stop mtv-web
sudo journalctl -u mtv-web -f        # log: method + path (không query/token) + status + ms
curl -s http://100.74.146.4:8080/healthz
```

Binary: `/opt/mtv-web/mtv-web`, unit: `/etc/systemd/system/mtv-web.service`,
dữ liệu: `/var/lib/mtv-web` (DynamicUser, `MemoryMax=512M`).

## Cập nhật binary

Build ngoài Oracle (glibc máy build ≤ 2.39), rồi:

```bash
scp mtv-web ubuntu@100.74.146.4:/tmp/mtv-web.new
ssh ubuntu@100.74.146.4 'sudo install -m 755 /tmp/mtv-web.new /opt/mtv-web/mtv-web && sudo systemctl restart mtv-web && curl -s http://100.74.146.4:8080/healthz'
```

## HTTPS / exit node

```bash
tailscale serve status
sudo tailscale serve --bg --https=8443 http://127.0.0.1:8080   # bật lại nếu mất
sudo tailscale serve reset                                    # rollback HTTPS (HTTP vẫn chạy)
tailscale status                                              # kiểm exit node oracle-us-exit còn "offers exit node"
```

## Bảo mật đã chốt

- Bind chỉ `127.0.0.1:8080` + `100.74.146.4:8080`, cấm `0.0.0.0`; iptables chỉ mở 22/80/443 công khai, 8080 không mở ingress OCI.
- SSRF guard ở `net::connect` của core (bật riêng cho web): mọi đích sau phân giải DNS, kể cả redirect, phải là IP công cộng; chặn loopback/private/CGNAT/link-local/metadata `169.254.169.254`/IPv6 ULA/mapped.
- `/api/manifest`, `/api/sub`: chỉ token server cấp, fetch ghim IP đã kiểm, cap 2 MB, rewrite URI về CDN, cắt quảng cáo KKPhim phía server (Safari native cũng sạch; VSMOV PNG-ngụy trang vẫn cần hls.js/MSE).
- Không bật debug 8790 / sync 8791 / SOCKS ra ngoài; log không chứa query/token/bí mật.
- Nguồn chết `hoathinh3d.pw`, `phim.nguonc.com` bị ẩn khỏi web; `phimmois.fun` → `phimmois.pro`.

## Giới hạn v1

- iPhone Safari: HLS native phát được, quảng cáo KKPhim đã cắt ở server; VSMOV có thể không phát (PNG-ngụy trang cần MSE). Chờ Saint test máy thật.
- Lịch sử/vị trí xem lưu `localStorage` từng trình duyệt, không đồng bộ với app TV.
- Nguồn embed chặn iframe: dùng nút "Mở trình phát ở tab mới".

## Khóa đăng nhập mã email (hostname công cộng)

`mtv.toanm.ap.vn` (qua Cloudflare Tunnel) bắt đăng nhập mã 6 số gửi email;
đường Tailscale nội bộ không khóa (đường cứu hộ khi gửi thư hỏng).
`/robots.txt` mở. Phiên cookie 24 giờ, mã 10 phút, dùng một lần/một thiết bị,
sai tối đa 5 lần/mã, gửi lại cách 60 giây.

Cấu hình `/var/lib/mtv-web/auth.json` (quyền 600, service DynamicUser đọc qua
StateDirectory; đặt file bằng root rồi `chown` theo user động hoặc để service
tự tạo thư mục trước):

```json
{
  "emails": ["maptoan@gmail.com", "toanmapct@gmail.com", "dotoan@nhiettam.vn"],
  "mail": { "provider": "resend", "api_key": "<khóa chỉ-gửi>", "from": "no-reply@toanm.ap.vn" }
}
```

- `from` bắt buộc domain đã verify trên Resend (SPF/DKIM); địa chỉ test
  `resend.dev` bị từ chối, trang báo tạm ngưng thay vì mở tự do.
- Nạp/xoay khóa không chạm khóa qua chat: sinh token trên Oracle
  (`openssl rand -hex 32` ghi `/var/lib/mtv-web/setup-token`, `chown` theo
  user service `mtv-web`, quyền 600), mở
  `https://mtv.toanm.ap.vn/setup-mail?token=<token>`, dán khóa Resend
  (chỉ-gửi, giới hạn domain khớp `from` nếu có). Trang gửi thư thử trước:
  khóa sai/domain chưa verify thì chưa lưu gì và token còn để thử lại;
  thành công thì ghi `auth.json` giữ nguyên allowlist, xóa token, không
  cần restart. Token hết hạn sau 60 phút (tự xóa); không dùng nữa thì
  xóa file token ngay.
  Chẩn đoán: 404 = chưa có/không đọc được token (kiểm owner), 403 = token
  sai, 429 = quá lượt chờ 10 phút. Sau nạp mở lại `/setup-mail` phải 404.
- Đổi email: sửa file + `systemctl restart mtv-web`.
- Thu hồi mọi phiên: xóa `/var/lib/mtv-web/session-secret` + restart.
  Đăng xuất thu hồi đúng phiên của thiết bị đó.
- Chẩn đoán gửi thư: `journalctl -u mtv-web` (lý do + mã HTTP Resend,
  không log mã/khóa) và `/healthz` qua Tailscale (`mailLastOkAt`,
  `mailLastError`).
- Nghiệm thu: đăng nhập thật cả 3 email, kiểm tra mục Spam, iOS 12,
  đăng xuất, mã hết hạn.

## Theme A′ (18/12/2026)

Token/logo/tên nguồn: `src/theme.rs`, đặc tả + tương phản `THEME-A.md`.
Đợt 4 hoãn: thanh đáy, hash route, phím tắt, tắt đèn, D-pad, lịch sử /lite.
