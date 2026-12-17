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
