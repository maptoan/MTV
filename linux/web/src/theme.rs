//! Theme A′ "Rạp tối cam đồng" (Saint duyệt 18/12/2026) — token dùng chung
//! cho bản đầy đủ (static/index.html chép cùng giá trị), /lite và đăng nhập.
//! Bảng tương phản đo số: linux/web/THEME-A.md.
//! bg #0b0b0f · surface #15151c · surface-2 #1c1c26 · border trang trí #262633
//! text #f5f2ec · muted #a8a29e · accent #fb923c · nút chính #c2410c (trắng 5,18:1)
//! viền control #78716c (≥3,52:1 trên mọi bề mặt) · danger #f87171 · ok #4ade80

/// Logo lục giác Mẫu 5 (design/logo.html concept j) rút gọn cho header/favicon:
/// khung lục giác viền gradient cam đồng + monogram MTV, nền trong suốt.
pub const LOGO_SVG: &str = r##"<svg viewBox="0 0 512 512" role="img" aria-label="MTV" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="mtvHex" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fb923c"/><stop offset="1" stop-color="#ea580c"/></linearGradient></defs><polygon points="256,22 460,139 460,373 256,490 52,373 52,139" fill="#14100d" stroke="url(#mtvHex)" stroke-width="18" stroke-linejoin="round"/><polygon points="256,50 436,153 436,359 256,462 76,359 76,153" fill="none" stroke="#fb923c" stroke-width="3" opacity=".45" stroke-linejoin="round"/><path d="M104 188 H134 L160 242 L186 188 H216 V324 H188 V238 L160 292 L132 238 V324 H104 Z" fill="#ffffff"/><path d="M226 188 H310 V214 H282 V324 H254 V214 H226 Z" fill="url(#mtvHex)"/><path d="M316 188 H346 L366 286 L386 188 H416 L380 324 H352 Z" fill="url(#mtvHex)"/></svg>"##;

/// Favicon SVG độc lập (cùng logo, có width/height cho trình duyệt cũ).
pub const FAVICON_SVG: &str = r##"<svg width="64" height="64" viewBox="0 0 512 512" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fb923c"/><stop offset="1" stop-color="#ea580c"/></linearGradient></defs><rect width="512" height="512" fill="#0b0b0f"/><polygon points="256,22 460,139 460,373 256,490 52,373 52,139" fill="#14100d" stroke="url(#g)" stroke-width="18" stroke-linejoin="round"/><path d="M104 188 H134 L160 242 L186 188 H216 V324 H188 V238 L160 292 L132 238 V324 H104 Z" fill="#ffffff"/><path d="M226 188 H310 V214 H282 V324 H254 V214 H226 Z" fill="url(#g)"/><path d="M316 188 H346 L366 286 L386 188 H416 L380 324 H352 Z" fill="url(#g)"/></svg>"##;

/// Manifest không service worker (chỉ tên/màu/icon cùng máy chủ).
pub const MANIFEST: &str = r##"{"name":"MTV","short_name":"MTV","start_url":"/","scope":"/","display":"standalone","background_color":"#0b0b0f","theme_color":"#0b0b0f","icons":[{"src":"/favicon.svg","sizes":"any","type":"image/svg+xml","purpose":"any"}]}"##;

/// Tên nguồn tiếng người theo host — bảng ánh xạ giao diện MỘT nơi phía Rust
/// (bản đầy đủ có bản sao SOURCE_NAMES trong index.html, giữ khớp nhau).
/// Ẩn tên miền kỹ thuật trên thẻ chính; chi tiết/tìm kiếm dùng tên này.
pub fn source_name(host: &str) -> String {
    let h = host.trim().to_ascii_lowercase();
    let h = h.strip_prefix("www.").unwrap_or(&h);
    match h {
        "yanhh3d.ee" => "YanHH3D".into(),
        "hoathinh3d.ee" => "Hoạt Hình 3D".into(),
        "hhkungfu.ee" => "HH Kungfu".into(),
        "phimmois.pro" | "phimmois.fun" => "Phim Mới".into(),
        "mephim.ddns.net" => "Mê Phim".into(),
        "kkphim.com" => "KKPhim".into(),
        "vsmov.com" => "VSMOV".into(),
        "sc.k-20.xyz" => "CLB Phim Xưa".into(),
        "dexter.pw" => "Phim Âu Mỹ 4K".into(),
        _ => {
            // Dự phòng: bỏ đuôi miền, viết hoa chữ đầu (không lộ nguyên host).
            let base = h.split('.').next().unwrap_or(h);
            let mut c = base.chars();
            match c.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
                None => "Nguồn phim".into(),
            }
        }
    }
}

/// Tên máy chủ phát tiếng người: giữ nhãn gốc khi đã rõ (Vietsub/Thuyết Minh),
/// dịch nhãn kỹ thuật thuần (embed/m3u8/page) sang tiếng người.
pub fn server_name(label: &str, kind: &str) -> String {
    let l = label.trim();
    match kind {
        "embed" if l.is_empty() || l.eq_ignore_ascii_case("embed") => "Trình phát nhúng".into(),
        "m3u8" if l.is_empty() => "HLS".into(),
        "page" => "Trình phát của trang".into(),
        _ if l.is_empty() => "Máy chủ phát".into(),
        _ => l.to_string(),
    }
}

/// Tách badge thẻ thành (huy hiệu tập, meta còn lại): badge có thể là
/// "Full" / "Tập 108" / "Tập 108 • 21 phút/tập • Vietsub • 2023 • …".
pub fn badge_parts(badge: Option<&str>) -> (Option<String>, Option<String>) {
    let Some(b) = badge.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, None);
    };
    let mut parts = b.split('•').map(str::trim).filter(|s| !s.is_empty());
    let first = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    let meta = if rest.is_empty() { None } else { Some(rest.join(" · ")) };
    (Some(first.to_string()), meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_names_human() {
        assert_eq!(source_name("www.kkphim.com"), "KKPhim");
        assert_eq!(source_name("yanhh3d.ee"), "YanHH3D");
        assert_eq!(source_name("sc.k-20.xyz"), "CLB Phim Xưa");
        assert_eq!(source_name("dexter.pw"), "Phim Âu Mỹ 4K");
        assert!(!source_name("mephim.ddns.net").contains("ddns"));
    }

    #[test]
    fn server_names_human() {
        assert_eq!(server_name("HLS", "m3u8"), "HLS");
        assert_eq!(server_name("HLS (bỏ quảng cáo)", "m3u8"), "HLS (bỏ quảng cáo)");
        assert_eq!(server_name("", "embed"), "Trình phát nhúng");
        assert_eq!(server_name("KKPhim Vietsub", "kk-vs"), "KKPhim Vietsub");
    }

    #[test]
    fn badge_split_real_meta() {
        assert_eq!(badge_parts(Some("Full")), (Some("Full".into()), None));
        let (b, m) = badge_parts(Some("Tập 108  •  21 phút/tập  •  Vietsub  •  2023"));
        assert_eq!(b.as_deref(), Some("Tập 108"));
        assert_eq!(m.as_deref(), Some("21 phút/tập · Vietsub · 2023"));
        assert_eq!(badge_parts(None), (None, None));
        assert_eq!(badge_parts(Some("  ")), (None, None));
    }

    #[test]
    fn logo_and_manifest() {
        assert!(LOGO_SVG.contains("<polygon") && LOGO_SVG.contains("#fb923c"));
        assert!(FAVICON_SVG.contains("viewBox"));
        let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
        assert_eq!(v["theme_color"], "#0b0b0f");
        assert!(v.get("serviceworker").is_none());
    }
}
