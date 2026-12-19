//! Bản nhẹ /lite cho Safari iOS 12+ (iPhone 5s/6/6s/SE đời đầu):
//! HTML dựng phía máy chủ, form/link thường, HLS gốc Safari, không framework.

use super::*;
use axum::http::HeaderMap;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Safari iOS <= 13 (trước iOS 14): gợi ý bản nhẹ. UA dạng
/// "Mozilla/5.0 (iPhone; CPU iPhone OS 12_5 like Mac OS X) ... Version/12.1 ... Safari".
pub fn old_ios_safari(ua: &str) -> bool {
    if !(ua.contains("iPhone") || ua.contains("iPad") || ua.contains("iPod")) {
        return false;
    }
    let Some(i) = ua.find("OS ") else { return false };
    let rest = &ua[i + 3..];
    let major: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    major.parse::<u32>().map(|v| v <= 13).unwrap_or(false)
}

/// Trình duyệt phát HLS gốc bằng thẻ <video>: Safari (iOS/macOS) và mọi trình duyệt
/// trên iOS/iPadOS (đều WebKit). Android/Chrome/Firefox/Edge desktop thì không.
pub fn native_hls(ua: &str) -> bool {
    if ua.contains("iPhone") || ua.contains("iPad") || ua.contains("iPod") {
        return true;
    }
    ua.contains("Safari/")
        && !ua.contains("Chrome/")
        && !ua.contains("Chromium/")
        && !ua.contains("Edg/")
        && !ua.contains("OPR/")
        && !ua.contains("Android")
}

/// CSS /lite theme A′: giá trị tĩnh (không var), nền đặc, iOS 12 an toàn:
/// -webkit-sticky, line-clamp -webkit-box, input/select 16px chống zoom,
/// chạm ≥44px, safe-area. CẤM aspect-ratio/focus-visible/inset/clamp/:is/:where
/// (test lite_css_ios12_safe grep kiểm chứng).
fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\">\
<meta name=\"theme-color\" content=\"#0b0b0f\">\
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\
<title>{} - MTV</title><style>\
*{{-webkit-box-sizing:border-box;box-sizing:border-box}}\
body{{font-family:-apple-system,Helvetica,Arial,sans-serif;background:#0b0b0f;color:#f5f2ec;margin:0;padding:0 10px;padding-left:calc(10px + env(safe-area-inset-left));padding-right:calc(10px + env(safe-area-inset-right));padding-bottom:calc(16px + env(safe-area-inset-bottom));line-height:1.45}}a{{color:#fb923c;text-decoration:none}}a:focus,input:focus,select:focus,summary:focus{{outline:2px solid #fb923c;outline-offset:2px}}h1{{font-size:22px;margin:14px 0 8px}}h2{{font-size:18px;margin:20px 0 8px}}.top{{position:-webkit-sticky;position:sticky;top:0;background:#0b0b0f;border-bottom:1px solid #262633;padding:6px 0;z-index:5}}.top .logo{{display:inline-block;vertical-align:middle;width:30px;height:30px}}.top .logo svg{{width:30px;height:30px;display:block}}.top a{{display:inline-block;min-height:44px;line-height:44px;padding:0 8px;vertical-align:middle;font-size:15px}}.top .brand{{color:#f5f2ec;font-weight:700;font-size:18px;padding-left:4px}}.grid{{overflow:hidden;font-size:0;max-width:1320px;margin:0 auto}}.card{{display:inline-block;vertical-align:top;width:31.33%;margin:1%;background:#15151c;border:1px solid #262633;border-radius:12px;overflow:hidden;font-size:13px}}.card a{{display:block;color:#f5f2ec}}.poster{{position:relative;padding-top:150%;background:#1c1c26;overflow:hidden}}.ph{{position:absolute;top:40%;left:0;right:0;text-align:center;color:#a8a29e;padding:0 6px;font-size:13px;line-height:17px}}.bg{{position:absolute;top:0;left:0;width:100%;height:100%;background-repeat:no-repeat;background-size:cover;background-position:center top}}.detailPoster{{position:relative;width:150px;height:225px;max-width:60%;background:#1c1c26;border:1px solid #262633;border-radius:12px;overflow:hidden;margin:10px 0}}.badge{{position:absolute;left:6px;bottom:6px;background:rgba(0,0,0,.78);color:#fff;font-size:12px;font-weight:600;padding:2px 7px;border-radius:999px}}.card .t{{padding:7px 8px 2px;font-size:13px;line-height:17px;height:43px;overflow:hidden;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;word-wrap:break-word}}.card .m{{padding:0 8px 8px;font-size:12px;line-height:16px;min-height:24px;color:#a8a29e;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}@media(min-width:600px){{.card{{width:23%}}}}@media(min-width:900px){{.card{{width:18%}}}}@media(min-width:1200px){{.card{{width:14.66%}}}}select{{font-size:16px;min-height:44px;padding:8px;border-radius:10px;border:1px solid #78716c;background:#1c1c26;color:#f5f2ec;max-width:100%;margin:2px 0}}label{{display:inline-block;margin:2px 8px 2px 0;color:#a8a29e;font-size:14px}}input[type=text]{{width:68%;min-height:44px;padding:9px 11px;font-size:16px;border-radius:10px;border:1px solid #78716c;background:#1c1c26;color:#f5f2ec}}input[type=submit]{{min-height:44px;padding:9px 16px;font-size:16px;font-weight:600;border-radius:10px;border:0;background:#c2410c;color:#fff;-webkit-appearance:none}}summary{{min-height:44px;line-height:44px;cursor:pointer;color:#fb923c;font-weight:600;font-size:16px}}.ep{{display:inline-block;margin:4px;padding:10px 14px;min-height:44px;background:#1c1c26;border:1px solid #78716c;border-radius:10px;color:#f5f2ec}}.ep.on{{background:#c2410c;border-color:#c2410c;color:#fff;font-weight:700}}video,iframe{{width:100%;background:#000;border:0;border-radius:12px}}video{{max-height:70vh}}iframe{{height:60vh}}.note{{color:#a8a29e;font-size:13px}}.warn{{color:#fb923c;font-size:15px}}.box{{background:#15151c;border:1px solid #262633;border-radius:12px;padding:14px;margin:12px 0}}.foot{{border-top:1px solid #262633;margin-top:28px;padding:14px 0;color:#a8a29e;font-size:13px}}.foot a{{display:inline-block;min-height:44px;line-height:44px;padding-right:14px}}</style></head><body>\
<div class=\"top\"><a href=\"/lite\" aria-label=\"MTV trang chủ bản nhẹ\"><span class=\"logo\">{}</span><span class=\"brand\">MTV</span></a><a href=\"/?full=1\">Bản đầy đủ</a><a href=\"/lite/history\">Lịch sử</a><a href=\"/lite/imdb\">IMDb</a><a href=\"/logout\">Đăng xuất</a></div>\
<form action=\"/lite/search\" method=\"get\" style=\"margin:12px 0\" role=\"search\">\
<input type=\"text\" name=\"q\" placeholder=\"Tìm phim...\" aria-label=\"Tìm phim\"> <select name=\"site\" aria-label=\"Nguồn\"><option value=\"\">Mọi nguồn</option><option value=\"https://www.kkphim.com\">KKPhim</option><option value=\"https://vsmov.com\">VSMOV</option><option value=\"https://yanhh3d.ee\">YanHH3D</option><option value=\"https://dexter.pw\">Phim Âu Mỹ 4K</option></select> <input type=\"submit\" value=\"Tìm\"></form>\
{}\
<div class=\"foot\"><a href=\"/lite/about\">Miễn trừ trách nhiệm</a><a href=\"/lite\">Trang chủ bản nhẹ</a><a href=\"/?full=1\">Bản đầy đủ cho máy mới</a></div></body></html>",
        esc(title),
        theme::LOGO_SVG,
        body
    ))
}

/// Poster không dùng <img>: CSP /lite script-src 'none' chặn onerror nên ảnh
/// hỏng hiện biểu tượng vỡ góc khung. background-image tải lỗi thì trong suốt,
/// lộ chữ dự phòng .ph phía dưới — khung sạch, không cần JS. Chỉ nhận URL
/// https không chứa ký tự phá chuỗi CSS url('...').
fn poster_bg(poster: Option<&str>) -> String {
    match poster.filter(|p| p.starts_with("https://") && !p.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'()\\<>".contains(c))) {
        Some(p) => format!("<div class=\"bg\" style=\"background-image:url('{}')\"></div>", esc(p)),
        None => String::new(),
    }
}

fn film_card(f: &Film) -> String {
    let (badge, meta) = theme::badge_parts(f.badge.as_deref());
    let badge_html = badge.as_deref().map(|b| format!("<span class=\"badge\">{}</span>", esc(b))).unwrap_or_default();
    let img = format!(
        "<div class=\"poster\"><span class=\"ph\">{}</span>{}{}</div>",
        esc(&f.title.chars().take(40).collect::<String>()),
        poster_bg(f.poster.as_deref()),
        badge_html
    );
    let mut meta_parts: Vec<String> = Vec::new();
    if let Some(m) = meta { meta_parts.push(m); }
    if let Some(im) = &f.imdb { meta_parts.push(im.label()); }
    // Luôn render .m (min-height 24px) để thẻ cùng hàng thẳng meta kể cả khi trống.
    // .t height 43px = padding 7+2 + 2 dòng x 17px (border-box), tên 2 dòng không đè meta.
    let meta_html = format!("<div class=\"m\">{}</div>", esc(&meta_parts.join(" · ")));
    format!(
        "<div class=\"card\"><a href=\"/lite/film?url={}\">{}<div class=\"t\">{}</div>{}</a></div>",
        enc(&f.url), img, esc(&f.title), meta_html
    )
}

fn err_page(msg: &str) -> Response {
    err_status(StatusCode::BAD_GATEWAY, msg)
}

fn err_status(code: StatusCode, msg: &str) -> Response {
    (code, page("Lỗi", &format!("<div class=\"box\" role=\"alert\"><p class=\"warn\">{}</p><p><a class=\"ep\" href=\"/lite\">Về trang chủ</a></p></div>", esc(msg)))).into_response()
}

fn lite_history(headers: &HeaderMap) -> Vec<(String,String,String)> {
    let raw = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()).unwrap_or("");
    for part in raw.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("mtv_lite_hist=") {
            let dec = super::percent_decode(v);
            return dec.split('\n').filter_map(|l| { let mut it=l.split('\t'); Some((it.next()?.to_string(), it.next()?.to_string(), it.next().unwrap_or("").to_string())) }).filter(|(f,e,_)| f.starts_with("http") && e.starts_with("http")).take(20).collect();
        }
    }
    Vec::new()
}
fn lite_history_cookie(headers: &HeaderMap, film: &str, ep: &str, title: &str) -> String {
    let mut items = vec![(film.to_string(), ep.to_string(), title.chars().take(80).collect::<String>())];
    for x in lite_history(headers) { if x.0 != film { items.push(x); } }
    items.truncate(20);
    let raw = items.iter().map(|(f,e,t)| format!("{f}\t{e}\t{}", t.replace(['\t','\n']," "))).collect::<Vec<_>>().join("\n");
    format!("mtv_lite_hist={}; Path=/lite; Max-Age=7776000; HttpOnly; Secure; SameSite=Lax", enc(&raw))
}
pub async fn lite_history_page(headers: HeaderMap) -> Response {
    let items = lite_history(&headers);
    let mut body = String::from("<h1>Lịch sử xem</h1><p class=\"note\">Lưu bằng cookie trên trình duyệt này (90 ngày). Máy dùng chung sẽ thấy lịch sử của nhau.</p>");
    if items.is_empty() { body.push_str("<div class=\"box\"><p>Chưa xem phim nào.</p></div>"); }
    for (film, ep, title) in &items {
        body.push_str(&format!("<p><a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1\">▶ {}</a> <a href=\"/lite/film?url={}\">Trang phim</a></p>", enc(ep), enc(film), esc(if title.is_empty(){"Xem tiếp"}else{title}), enc(film)));
    }
    if !items.is_empty() { body.push_str("<p><a class=\"ep\" href=\"/lite/history/clear\">Xóa lịch sử</a></p>"); }
    page("Lịch sử", &body).into_response()
}
pub async fn lite_history_clear() -> Response {
    let mut r = page("Lịch sử", "<h1>Đã xóa lịch sử</h1><p><a class=\"ep\" href=\"/lite\">Về trang chủ</a></p>").into_response();
    r.headers_mut().insert(header::SET_COOKIE, "mtv_lite_hist=; Path=/lite; Max-Age=0; HttpOnly; Secure; SameSite=Lax".parse().unwrap());
    r
}
pub async fn lite_about() -> Response {
    page("Miễn trừ trách nhiệm", "<h1>Miễn trừ trách nhiệm</h1><div class=\"box\"><p>MTV chỉ tổng hợp liên kết và thông tin phim từ các nguồn công khai trên Internet, không lưu trữ video trên máy chủ của mình. Nội dung thuộc trách nhiệm của nguồn phát.</p><p>Bản nhẹ dành cho máy cũ; một số nguồn/trình phát nhúng có thể kèm quảng cáo của trang gốc.</p></div>").into_response()
}
pub async fn lite_imdb(State(app): State<App>) -> Response {
    let _p = match app.permit().await { Ok(p)=>p, Err(e)=>return err_page(&e.1) };
    match cbtv::imdb_top::page(false).await {
        Ok(pg) => { let mut body=String::from("<h1>Điểm IMDb cao</h1><p class=\"note\">Xếp trong các phim mới cập nhật của KKPhim.</p>");
            for s in &pg.sections { body.push_str(&format!("<h2>{}</h2><div class=\"grid\">", esc(&s.title))); for f in &s.films { body.push_str(&film_card(f)); } body.push_str("</div>"); }
            page("Điểm IMDb cao", &body).into_response() }
        Err(e) => err_page(&cbtv::util::friendly(&e)),
    }
}
pub async fn lite_home(State(app): State<App>, headers: HeaderMap) -> Response {
    let cached = {
        let c = app.home_cache.lock().unwrap();
        c.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(600)).map(|(_, v)| v.clone())
    };
    let v = match cached {
        Some(v) => v,
        None => match app.permit().await {
            Ok(_p) => {
                let snap = cbtv::home_feed::load(cbtv::home_feed::make_plan(true)).await;
                let rows: Vec<Value> = snap
                    .rows
                    .iter()
                    .filter(|r| !r.cards.is_empty())
                    .map(|r| json!({ "id": r.id, "title": r.title, "more": r.more, "cards": r.cards.iter().take(40).map(|c| json!({ "film": c.film, "chip": c.chip })).collect::<Vec<_>>() }))
                    .collect();
                let v = json!({ "rows": rows, "note": snap.note });
                *app.home_cache.lock().unwrap() = Some((Instant::now(), v.clone()));
                v
            }
            Err(e) => return err_page(&e.1),
        },
    };
    let mut body = String::new();
    let hist = lite_history(&headers);
    if !hist.is_empty() { body.push_str("<h2>Tiếp tục xem</h2>"); for (film, ep, title) in hist.iter().take(10) { body.push_str(&format!("<p><a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1\">▶ {}</a></p>", enc(ep), enc(film), esc(if title.is_empty(){"Xem tiếp"}else{title}))); } }
    body.push_str("<p>");
    for t in ["Hoạt hình Trung Quốc","Kiếm hiệp","Phim Hàn Quốc","Phim lẻ Âu Mỹ","Anime Nhật","Thuyết minh"] { body.push_str(&format!("<a class=\"ep\" href=\"/lite/search?q={}\">{}</a>", enc(t), esc(t))); }
    body.push_str("</p>");
    if let Some(rows) = v.get("rows").and_then(|r| r.as_array()) {
        for r in rows {
            body.push_str(&format!("<h2>{}</h2><div class=\"grid\">", esc(r.get("title").and_then(|t| t.as_str()).unwrap_or(""))));
            if let Some(cards) = r.get("cards").and_then(|c| c.as_array()) {
                for c in cards.iter().take(if r.get("more").and_then(|m| m.as_str()).is_some() { 12 } else { 24 }) {
                    if let Ok(f) = serde_json::from_value::<Film>(c.get("film").cloned().unwrap_or(Value::Null)) {
                        body.push_str(&film_card(&f));
                    }
                }
            }
            body.push_str("</div>");
            if let Some(more) = r.get("more").and_then(|m| m.as_str()) {
                body.push_str(&format!("<p><a href=\"/lite/list?url={}\">Xem thêm →</a></p>", enc(more)));
            }
        }
    }
    if body.is_empty() {
        body = "<p class=\"warn\">Chưa lấy được danh sách phim, thử tìm kiếm phía trên.</p>".into();
    }
    let form = filter_form(&browse::Params { site: "https://www.kkphim.com".into(), page: 1, ..Default::default() }, false);
    page("Trang chủ", &format!("{form}<p><a href=\"/lite/browse?site={}\">Phim mới cập nhật →</a></p>{body}", enc("https://www.kkphim.com"))).into_response()
}

pub async fn lite_search(State(app): State<App>, Query(q): Query<Q>) -> Response {
    let query = q.q.clone().unwrap_or_default();
    if query.trim().is_empty() || query.len() > 200 {
        return err_status(StatusCode::BAD_REQUEST, "Từ khóa không hợp lệ.");
    }
    let _p = match app.permit().await {
        Ok(p) => p,
        Err(e) => return err_page(&e.1),
    };
    match (match q.site.as_deref().filter(|x| check_user_url(x).is_ok()) { Some(site) => cbtv::site::search(&query, Some(site)).await, None => cbtv::site::search_all(&query).await }) {
        Ok(mut page_data) => {
            super::filter_search(&mut page_data, &query);
            let mut body = format!("<h1>Kết quả: {}</h1>", esc(&query));
            if !page_data.skipped_hosts.is_empty() {
                let skipped: Vec<String> = page_data.skipped_hosts.iter().map(|h| theme::source_name(h)).collect();
                body.push_str(&format!("<p class=\"note\">Nguồn đang nghỉ, đã bỏ qua: {}</p>", esc(&skipped.join(", "))));
            }
            let total: usize = page_data.films.len() + page_data.sections.iter().map(|s| s.films.len()).sum::<usize>();
            if total == 0 {
                body.push_str("<div class=\"box\"><p class=\"warn\">Không tìm thấy phim nào khớp từ khóa.</p><p class=\"note\">Thử bỏ dấu, rút ngắn từ khóa, hoặc tìm theo tên tiếng Anh.</p></div>");
            }
            if !page_data.films.is_empty() {
                body.push_str("<div class=\"grid\">");
                for f in &page_data.films {
                    body.push_str(&film_card(f));
                }
                body.push_str("</div>");
            }
            for s in &page_data.sections {
                let head = match s.title.split_once(" — ") { Some((host, rest)) => format!("{} — {}", theme::source_name(host), rest), None => theme::source_name(&s.title) };
                body.push_str(&format!("<h2>{}</h2><div class=\"grid\">", esc(&head)));
                for f in &s.films {
                    body.push_str(&film_card(f));
                }
                body.push_str("</div>");
            }
            page("Tìm phim", &body).into_response()
        }
        Err(e) => err_page(&cbtv::util::friendly(&e)),
    }
}

pub async fn lite_film(State(app): State<App>, Query(q): Query<Q>) -> Response {
    let url = match check_user_url(q.url.as_deref().unwrap_or("")) {
        Ok(u) => u,
        Err(e) => return err_status(e.0, &e.1),
    };
    let _p = match app.permit().await {
        Ok(p) => p,
        Err(e) => return err_page(&e.1),
    };
    match cbtv::site::detail(&url).await {
        Ok(d) => {
            let mut body = format!("<h1>{}</h1>", esc(&d.title));
            if let Some(o) = &d.other_title {
                body.push_str(&format!("<p class=\"note\">{}</p>", esc(o)));
            }
            if d.poster.as_deref().is_some_and(|p| p.starts_with("https://")) {
                body.push_str(&format!(
                    "<div class=\"detailPoster\" role=\"img\" aria-label=\"Poster {}\"><span class=\"ph\">{}</span>{}</div>",
                    esc(&d.title),
                    esc(&d.title.chars().take(40).collect::<String>()),
                    poster_bg(d.poster.as_deref())
                ));
            }
            let mut labels = vec![theme::source_name(&cbtv::site::host_of(&url).unwrap_or_default())];
            if let Some(info) = &d.info {
                labels.extend(info.split('•').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()));
            }
            body.push_str("<div class=\"labels\">");
            for l in &labels {
                body.push_str(&format!("<span class=\"label\">{}</span>", esc(l)));
            }
            body.push_str("</div>");
            if let Some(desc) = &d.description {
                let short: String = desc.chars().take(600).collect();
                body.push_str(&format!("<p>{}</p>", esc(&short)));
            }
            if let Some(first) = d.groups.first().and_then(|g| g.episodes.first()) {
                body.push_str(&format!("<p><a class=\"ep big\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1\">▶ Xem ngay</a></p>", enc(&first.url), enc(&url)));
            }
            body.push_str("<div class=\"clear\"></div>");
            if d.groups.is_empty() {
                body.push_str("<div class=\"box\"><p class=\"warn\">Nguồn chưa có danh sách tập cho phim này. Thử tìm phim này ở nguồn khác.</p></div>");
            }
            for g in &d.groups {
                body.push_str(&format!("<h2>{}</h2>", esc(&g.name)));
                let eps: Vec<_> = g.episodes.iter().take(600).collect();
                if eps.len() <= 50 {
                    for ep in &eps {
                        body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1\">{}</a>", enc(&ep.url), enc(&url), esc(&ep.title)));
                    }
                } else {
                    for (ci, chunk) in eps.chunks(50).enumerate() {
                        body.push_str(&format!("<details{}><summary>Tập {}–{}</summary>", if ci == 0 { " open" } else { "" }, ci * 50 + 1, ci * 50 + chunk.len()));
                        for ep in chunk {
                            body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1\">{}</a>", enc(&ep.url), enc(&url), esc(&ep.title)));
                        }
                        body.push_str("</details>");
                    }
                }
            }
            page(&d.title, &body).into_response()
        }
        Err(e) => err_page(&cbtv::util::friendly(&e)),
    }
}

fn server_links(ep: &str, film: Option<&str>, servers: &[Server], current: &str) -> String {
    if servers.is_empty() {
        return String::new();
    }
    let mut h = String::from("<p class=\"note\">Máy chủ phát: ");
    for sv in servers {
        let on = sv.kind == current;
        h.push_str(&format!(
            "<a class=\"ep{}\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1&amp;server={}\">{}{}</a>",
            if on { " on" } else { "" },
            enc(ep),
            enc(film.unwrap_or("")),
            enc(&sv.kind),
            if on { "✓ " } else { "" },
            esc(&theme::server_name(&sv.label, &sv.kind))
        ));
    }
    h.push_str("</p>");
    h
}

pub async fn lite_watch(State(app): State<App>, headers: HeaderMap, Query(q): Query<Q>) -> Response {
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let can_hls = native_hls(ua);
    let ep = match check_user_url(q.ep.as_deref().unwrap_or("")) {
        Ok(u) => u,
        Err(e) => return err_status(e.0, &e.1),
    };
    let _p = match app.permit().await {
        Ok(p) => p,
        Err(e) => return err_page(&e.1),
    };
    let film = q.film.clone().filter(|f| check_user_url(f).is_ok());
    let src = match super::episode_source(&ep, film.as_deref()).await {
        Ok(s) => s,
        Err(e) => return err_status(e.0, &e.1),
    };
    let mut body = String::from("<h1>Xem phim</h1>");
    let mut hist_title = String::new();
    // Tập trước/tiếp theo trong cùng nhóm tập (link thường, không JS).
    if let Some(f) = &film {
        if let Ok(d) = cbtv::site::detail(f).await {
            body.push_str(&format!("<p><a href=\"/lite/film?url={}\">← {}</a></p>", enc(f), esc(&d.title))); hist_title = d.title.clone();
            for g in &d.groups {
                if let Some(i) = g.episodes.iter().position(|e| e.url == ep) {
                    body.push_str("<p>");
                    if i > 0 {
                        let p = &g.episodes[i - 1];
                        body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1&amp;server={}\">← Tập trước ({})</a>", enc(&p.url), enc(f), enc(q.server.as_deref().unwrap_or("")), esc(&p.title)));
                    }
                    if i + 1 < g.episodes.len() {
                        let n = &g.episodes[i + 1];
                        body.push_str(&format!("<a class=\"ep big\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1&amp;server={}\">Tập tiếp theo ({}) →</a>", enc(&n.url), enc(f), enc(q.server.as_deref().unwrap_or("")), esc(&n.title)));
                    }
                    body.push_str("</p>");
                    break;
                }
            }
        }
    }
    let want = q.server.clone().unwrap_or_default();
    if src.page_only() || want == EpisodeSource::PAGE_SERVER {
        if !src.page_only() { body.push_str(&server_links(&ep, film.as_deref(), &src.servers, EpisodeSource::PAGE_SERVER)); }
        body.push_str(&format!(
            "<p class=\"warn\">Nguồn này chỉ có trình phát của trang gốc, có thể kèm quảng cáo.</p>\
<div class=\"frame\"><iframe src=\"{}\" sandbox=\"allow-scripts allow-presentation\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe></div>",
            esc(&ep)
        ));
        return page("Xem phim", &body).into_response();
    }
    let ep_host0 = cbtv::site::host_of(&ep).unwrap_or_default();
    // Không phát HLS gốc (Android/Chrome desktop): mặc định máy chủ nhúng trước,
    // HLS vẫn chọn tay được ở hàng đổi máy chủ. Safari giữ HLS trước, trừ VSMOV
    // và nguồn HTML có dự phòng KKPhim (streamfree proxied không đáng tin).
    let prefer_embed = want.is_empty() && (!can_hls || ep_host0.contains("vsmov"));
    let embed_first = src.servers.iter().find(|s| s.kind == "embed")
        .or_else(|| src.servers.iter().find(|s| s.kind.starts_with("kk-")))
        .or_else(|| src.servers.iter().find(|s| s.kind.starts_with("nc-")));
    let server = src.servers.iter().find(|s| s.kind == want)
        .or_else(|| if prefer_embed { embed_first } else { super::default_server(&src.servers) })
        .or_else(|| src.servers.first()).cloned();
    body.push_str(&server_links(&ep, film.as_deref(), &src.servers, server.as_ref().map(|x| x.kind.as_str()).unwrap_or("")));
    let video = match cbtv::site::video_of_pref(&src, server.as_ref(), !can_hls).await {
        Ok(v) => v,
        Err(e) => return err_page(&cbtv::util::friendly(&e)),
    };
    let m3u8 = url::Url::parse(&video.url).map(|u| u.path().to_ascii_lowercase().ends_with(".m3u8")).unwrap_or(false);
    let is_hls = video.file || video.hls || m3u8;
    let ep_host = cbtv::site::host_of(&ep).unwrap_or_default();
    let is_kk_backup = server.as_ref().map(|s| s.kind.starts_with("kk-")).unwrap_or(false);
    if is_kk_backup && is_hls && !video.file && !can_hls {
        // Android/Chrome: nhúng trình phát phimapi như tập KKPhim (phát được ngay).
        let enc_url: String = url::form_urlencoded::byte_serialize(video.url.as_bytes()).collect();
        body.push_str(&format!(
            "<p class=\"note\">Máy chủ dự phòng KKPhim. Không phát được? Đổi máy chủ phát phía trên.</p>\
<div class=\"frame\"><iframe src=\"https://player.phimapi.com/player/?url={enc_url}\" sandbox=\"allow-scripts allow-same-origin allow-presentation\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe></div>"
        ));
    } else if is_hls && !video.file {
        // Safari cũ phát HLS gốc; manifest qua token để cắt quảng cáo phía máy chủ.
        // direct=1: trình duyệt tải thẳng CDN khi máy chủ bị CDN chặn theo IP.
        let cdn_blocks_server = ep_host.contains("kkphim") || ep_host.contains("dexter") || is_kk_backup;
        let vsrc = if q.direct.as_deref() == Some("1") || (cdn_blocks_server && q.direct.as_deref() != Some("0")) {
            video.url.clone()
        } else {
            format!("/api/manifest?token={}", app.issue(&video.url, &ep, "manifest"))
        };
        let sub_idx: i64 = q.sub.as_deref().and_then(|x| x.parse().ok()).unwrap_or(0);
        let track = if sub_idx >= 0 {
            video.subs.get(sub_idx as usize).map(|t| format!("<track kind=\"subtitles\" srclang=\"{}\" label=\"{}\" src=\"/api/sub?token={}\" default>", esc(&t.lang), esc(&t.label), app.issue(&t.url, &ep, "sub")))
                .or_else(|| video.subtitle.as_ref().map(|u| format!("<track kind=\"subtitles\" srclang=\"vi\" label=\"Phụ đề\" src=\"/api/sub?token={}\" default>", app.issue(u, &ep, "sub"))))
                .unwrap_or_default()
        } else { String::new() };
        if !video.subs.is_empty() {
            body.push_str("<p class=\"note\">Phụ đề: ");
            let off_cls = if sub_idx < 0 { " on" } else { "" };
            body.push_str(&format!("<a class=\"ep{}\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1&amp;server={}&amp;sub=-1\">Tắt</a>", off_cls, enc(&ep), enc(film.as_deref().unwrap_or("")), enc(server.as_ref().map(|x| x.kind.as_str()).unwrap_or(""))));
            for (i,t) in video.subs.iter().enumerate() {
                let cls = if sub_idx == i as i64 { " on" } else { "" };
                body.push_str(&format!("<a class=\"ep{}\" href=\"/lite/watch?ep={}&amp;film={}&amp;play=1&amp;server={}&amp;sub={}\">{}</a>", cls, enc(&ep), enc(film.as_deref().unwrap_or("")), enc(server.as_ref().map(|x| x.kind.as_str()).unwrap_or("")), i, esc(&t.label)));
            }
            body.push_str("</p>");
        }
        if !can_hls {
            let has_embed = src.servers.len() > 1 && src.servers.iter().any(|s| s.kind.contains("embed"));
            body.push_str(if has_embed {
                "<p class=\"warn\">Trình duyệt này không phát trực tiếp định dạng HLS. Hãy đổi máy chủ phát phía trên sang trình phát nhúng, hoặc mở <a href=\"/?full=1\">bản đầy đủ</a>.</p>"
            } else {
                "<p class=\"warn\">Trình duyệt này không phát trực tiếp định dạng HLS. Hãy mở <a href=\"/?full=1\">bản đầy đủ</a> để xem phim này.</p>"
            });
        }
        let intent = q.play.as_deref() == Some("1");
        if intent && can_hls {
            body.push_str("<p class=\"note\">Đang tự phát tắt tiếng (giới hạn trình duyệt). Chạm biểu tượng loa trên trình phát để bật tiếng.</p>");
        }
        let ap = if intent { " autoplay muted" } else { "" };
        body.push_str(&format!("<div class=\"frame\"><video controls playsinline webkit-playsinline{ap} preload=\"{}\" referrerpolicy=\"no-referrer\" src=\"{}\">{}</video></div>", if intent { "auto" } else { "metadata" }, esc(&vsrc), track));
        if ep_host.contains("vsmov") {
            body.push_str("<p class=\"warn\">Nguồn này dùng đoạn phim ngụy trang, Safari đời cũ thường không phát được. Hãy thử máy chủ phát khác hoặc bản đầy đủ trên máy mới.</p>");
        }
        body.push_str(&format!(
            "<p class=\"note\">Không phát được? <a href=\"/lite/watch?ep={}&amp;direct=1&amp;play=1\">Thử tải thẳng từ nguồn</a> hoặc đổi máy chủ phát phía trên.</p>",
            enc(&ep)
        ));
    } else if is_hls {
        let ap = if q.play.as_deref() == Some("1") { " autoplay muted" } else { "" };
        body.push_str(&format!("<div class=\"frame\"><video controls playsinline webkit-playsinline{ap} preload=\"auto\" referrerpolicy=\"no-referrer\" src=\"{}\"></video></div>", esc(&video.url)));
    } else {
        // Qua /player/embed (token): nguồn khóa Referer như streamfree được
        // máy chủ tải hộ; sandbox không allow-same-origin để mã nguồn không
        // chạm được phiên MTV.
        let vhost = cbtv::site::host_of(&video.url).unwrap_or_default();
        let (isrc, sandbox) = if vhost == "streamfree.vip" || vhost.ends_with(".streamfree.vip") {
            (format!("/player/embed?token={}", app.issue(&video.url, &ep, "embed")), "allow-scripts allow-presentation")
        } else {
            (video.url.clone(), "allow-scripts allow-same-origin allow-presentation")
        };
        body.push_str(&format!(
            "<p class=\"note\">Nguồn nhúng, có thể kèm quảng cáo của trang gốc. Không phát được? <a href=\"{}\" target=\"_blank\" rel=\"noopener\">Mở trang tập gốc</a>.</p>\
<div class=\"frame\"><iframe src=\"{}\" sandbox=\"{}\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe></div>",
            esc(&ep),
            esc(&isrc),
            sandbox
        ));
    }
    let mut resp = page("Xem phim", &body).into_response();
    if let Some(f) = &film {
        if let Ok(v) = lite_history_cookie(&headers, f, &ep, &hist_title).parse() {
            resp.headers_mut().insert(header::SET_COOKIE, v);
        }
    }
    resp
}


fn select_html(name: &str, label: &str, opts: &[(String, String)], cur: &str) -> String {
    if opts.is_empty() {
        return format!("<label>{label} <select name=\"{name}\" disabled><option>Nguồn không hỗ trợ</option></select></label> ");
    }
    let mut h = format!("<label>{label} <select name=\"{name}\"><option value=\"\">Tất cả</option>");
    for (slug, lab) in opts {
        // Nguồn đang nghỉ: nhãn "(đang nghỉ)" và disabled, không chọn được rồi mới báo lỗi.
        let resting = name == "site" && cbtv::feed::resting(&cbtv::site::host_of(slug).unwrap_or_default());
        h.push_str(&format!(
            "<option value=\"{}\"{}>{}{}</option>",
            esc(slug),
            if resting { " disabled" } else if slug == cur { " selected" } else { "" },
            esc(lab),
            if resting { " (đang nghỉ)" } else { "" }
        ));
    }
    h.push_str("</select></label> ");
    h
}

pub fn filter_form(p: &browse::Params, open: bool) -> String {
    let sites: Vec<(String, String)> = LIVE_SITES.iter().map(|s| (s.to_string(), theme::source_name(&cbtv::site::host_of(s).unwrap_or_default()))).collect();
    let years: Vec<(String, String)> = if browse::supports_year(&p.site) {
        (1990..=browse::current_year()).rev().map(|y| (y.to_string(), y.to_string())).collect()
    } else { Vec::new() };
    format!(
        "<details{}><summary>Lọc phim</summary><form action=\"/lite/browse\" method=\"get\" style=\"margin:10px 0\">\
{}{}{}{}{}\
<input type=\"submit\" value=\"Lọc phim\"> <a class=\"ep\" href=\"/lite\">Xóa lọc</a></form></details>",
        if open { " open" } else { "" },
        select_html("site", "Nguồn", &sites, &p.site),
        select_html("kind", "Phân nhóm", &browse::kinds(&p.site), &p.kind),
        select_html("genre", "Thể loại", &browse::genres(&p.site), &p.genre),
        select_html("country", "Quốc gia", &browse::countries(&p.site), &p.country),
        select_html("year", "Năm", &years, &p.year),
    )
}

fn browse_qs(p: &browse::Params, page: i64, cursor: i64) -> String {
    format!("/lite/browse?site={}&kind={}&genre={}&country={}&year={}&page={}&cursor={}",
        enc(&p.site), enc(&p.kind), enc(&p.genre), enc(&p.country), enc(&p.year), page, cursor)
}

pub async fn lite_browse(State(app): State<App>, Query(q): Query<Q>) -> Response {
    let mut p = browse_params(&q);
    // Đổi nguồn: bỏ tiêu chí không thuộc nguồn mới thay vì báo lỗi.
    let mut dropped = Vec::new();
    let keep = |v: &mut String, list: &[(String, String)], name: &'static str, dropped: &mut Vec<&'static str>| {
        if !v.is_empty() && !list.iter().any(|(s, _)| s == v) { v.clear(); dropped.push(name); }
    };
    keep(&mut p.kind, &browse::kinds(&p.site), "phân nhóm", &mut dropped);
    keep(&mut p.genre, &browse::genres(&p.site), "thể loại", &mut dropped);
    keep(&mut p.country, &browse::countries(&p.site), "quốc gia", &mut dropped);
    if !p.year.is_empty() && !browse::supports_year(&p.site) { p.year.clear(); dropped.push("năm"); }
    let form = filter_form(&p, true);
    match browse_page(&app, &p).await {
        Ok(v) => {
            let films: Vec<Film> = serde_json::from_value(v.get("films").cloned().unwrap_or(Value::Null)).unwrap_or_default();
            let src_name = theme::source_name(&cbtv::site::host_of(&p.site).unwrap_or_default());
            let mut body = format!("{form}<h1>Phim · {}</h1>", esc(&src_name));
            if !dropped.is_empty() {
                body.push_str(&format!("<p class=\"note\">Đã bỏ lọc {} vì nguồn này không hỗ trợ.</p>", dropped.join(", ")));
            }
            if let Some(note) = v.get("note").and_then(|n| n.as_str()).filter(|n| !n.is_empty()) {
                body.push_str(&format!("<p class=\"note\">{}</p>", esc(note)));
            }
            if films.is_empty() {
                body.push_str("<p class=\"warn\">Không có phim nào khớp bộ lọc này.</p>");
                // Bỏ từng tiêu chí một chạm.
                for (name, clear) in [("phân nhóm", 0), ("thể loại", 1), ("quốc gia", 2), ("năm", 3)] {
                    let mut p2 = p.clone();
                    let had = match clear { 0 => !p2.kind.is_empty(), 1 => !p2.genre.is_empty(), 2 => !p2.country.is_empty(), _ => !p2.year.is_empty() };
                    if had {
                        match clear { 0 => p2.kind.clear(), 1 => p2.genre.clear(), 2 => p2.country.clear(), _ => p2.year.clear() }
                        body.push_str(&format!("<p><a href=\"{}\">Bỏ lọc {name}</a></p>", browse_qs(&p2, 1, 0)));
                    }
                }
            }
            body.push_str("<div class=\"grid\">");
            for f in &films { body.push_str(&film_card(f)); }
            body.push_str("</div>");
            let has_next = v.get("hasNext").and_then(|x| x.as_bool()).unwrap_or(false);
            let next_cursor = v.get("nextCursor").and_then(|x| x.as_i64()).unwrap_or(0);
            body.push_str(&format!("<p class=\"note\">Trang {}</p><p>", p.page));
            if p.page > 1 && p.cursor == 0 {
                body.push_str(&format!("<a class=\"ep\" href=\"{}\">← Trang trước</a>", browse_qs(&p, p.page - 1, 0)));
            }
            if p.cursor > 0 {
                body.push_str(&format!("<a class=\"ep\" href=\"{}\">Trang đầu</a>", browse_qs(&p, 1, 0)));
            }
            if has_next {
                body.push_str(&format!("<a class=\"ep\" href=\"{}\">Trang sau →</a>", browse_qs(&p, p.page + 1, next_cursor)));
            }
            body.push_str("</p>");
            page("Lọc phim", &body).into_response()
        }
        Err(e) => (e.0, page("Lọc phim", &format!("{form}<p class=\"warn\">{}</p>", esc(&e.1)))).into_response(),
    }
}

pub async fn lite_list(State(app): State<App>, Query(q): Query<Q>) -> Response {
    let url = match check_user_url(q.url.as_deref().unwrap_or("")) {
        Ok(u) => u,
        Err(e) => return err_status(e.0, &e.1),
    };
    let _p = match app.permit().await {
        Ok(p) => p,
        Err(e) => return err_page(&e.1),
    };
    match cbtv::site::list(&url).await {
        Ok(page_data) => {
            let mut films = page_data.films.clone();
            for sec in &page_data.sections { films.extend(sec.films.iter().cloned()); }
            let mut body = String::from("<h1>Danh sách phim</h1>");
            if films.is_empty() {
                body.push_str("<p class=\"warn\">Danh sách này đang trống.</p>");
            }
            body.push_str("<div class=\"grid\">");
            for f in &films { body.push_str(&film_card(f)); }
            body.push_str("</div>");
            if let Some(next) = page_data.next_url.as_deref().filter(|n| check_user_url(n).is_ok()) {
                body.push_str(&format!("<p><a class=\"ep\" href=\"/lite/list?url={}\">Trang sau →</a></p>", enc(next)));
            }
            page("Danh sách phim", &body).into_response()
        }
        Err(e) => err_page(&cbtv::util::friendly(&e)),
    }
}

/// Trang chủ bản đầy đủ: Safari iOS cũ tự sang /lite, trừ khi đã chọn bản đầy đủ.
pub async fn root(headers: HeaderMap, Query(q): Query<Q>) -> Response {
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let cookie_full = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .map(|c| c.split(';').any(|p| p.trim() == "mtv_full=1"))
        .unwrap_or(false);
    if q.full.as_deref() == Some("1") {
        let mut r = Html(SPA).into_response();
        r.headers_mut().insert(header::SET_COOKIE, "mtv_full=1; Path=/; Max-Age=2592000; SameSite=Lax".parse().unwrap());
        return r;
    }
    if old_ios_safari(ua) && !cookie_full {
        let mut r = (StatusCode::FOUND, [(header::LOCATION, "/lite")]).into_response();
        r.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
        return r;
    }
    Html(SPA).into_response()
}

#[cfg(test)]
mod lite_tests {
    use super::*;

    #[test]
    fn ua_old_ios() {
        assert!(old_ios_safari("Mozilla/5.0 (iPhone; CPU iPhone OS 12_5_7 like Mac OS X) AppleWebKit/605.1.15 Version/12.1.2 Mobile/15E148 Safari/604.1"));
        assert!(old_ios_safari("Mozilla/5.0 (iPad; CPU OS 13_7 like Mac OS X) AppleWebKit/605.1.15 Version/13.1.2 Safari/604.1"));
        assert!(!old_ios_safari("Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 Version/17.4 Mobile/15E148 Safari/604.1"));
        assert!(!old_ios_safari("Mozilla/5.0 (Linux; Android 13) Chrome/120 Mobile Safari/537.36"));
    }

    #[test]
    fn ua_native_hls() {
        assert!(native_hls("Mozilla/5.0 (iPhone; CPU iPhone OS 12_5_7 like Mac OS X) AppleWebKit/605.1.15 Version/12.1.2 Mobile/15E148 Safari/604.1"));
        assert!(native_hls("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17.4 Safari/605.1.15"));
        assert!(!native_hls("Mozilla/5.0 (Linux; Android 14; SM-S918B) AppleWebKit/537.36 Chrome/120.0.0.0 Mobile Safari/537.36"));
        assert!(!native_hls("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0"));
        assert!(!native_hls("Mozilla/5.0 (X11; Linux x86_64; rv:121.0) Gecko/20100101 Firefox/121.0"));
    }

    #[test]
    fn lite_css_ios12_safe_and_theme() {
        let p = page("x", "y").0;
        for bad in ["aspect-ratio", "focus-visible", "inset:", "clamp(", ":is(", ":where(", "backdrop-filter"] {
            assert!(!p.contains(bad), "CSS lite cấm {bad}");
        }
        for ok in ["#0b0b0f", "#c2410c", "-webkit-sticky", "-webkit-line-clamp", "safe-area-inset", "min-height:44px", "font-size:16px", "/favicon.svg", "<polygon"] {
            assert!(p.contains(ok), "thiếu {ok}");
        }
        let f = Film::new("https://www.kkphim.com/phim/x", "Phim X", Some("https://img.example/x.jpg".into()), Some("Tập 3 • 2024 • Hành động".into()));
        let c = film_card(&f);
        assert!(c.contains("class=\"badge\">Tập 3<"), "{c}");
        assert!(c.contains("2024 · Hành động"), "{c}");
    }

    #[test]
    fn lite_card_poster_fallback_no_broken_icon_no_overlap() {
        // Poster qua background-image + chữ dự phòng: tải lỗi không icon vỡ,
        // không <img>/onerror (CSP script-src 'none' chặn JS ở /lite).
        let p = page("x", "y").0;
        assert!(p.contains("height:43px"), "tên 2 dòng: 7+2x17+2=43px border-box");
        assert!(p.contains("min-height:24px"), "meta luôn giữ 1 dòng");
        assert!(p.contains("background-size:cover"));
        let f = Film::new("https://www.kkphim.com/phim/x", "Tên phim rất dài hai dòng", Some("https://img.example/x.jpg?a=1&b=2".into()), None);
        let c = film_card(&f);
        assert!(!c.contains("<img") && !c.contains("onerror"), "{c}");
        assert!(c.contains("class=\"ph\">Tên phim"), "{c}");
        assert!(c.contains("background-image:url('https://img.example/x.jpg?a=1&amp;b=2')"), "{c}");
        assert!(c.contains("<div class=\"m\"></div>"), "meta trống vẫn render giữ hàng: {c}");
        // URL phá chuỗi CSS / không https: bỏ nền, chỉ còn chữ dự phòng.
        for bad in ["https://img.example/x');evil.jpg", "https://img.example/x y.jpg", "http://img.example/x.jpg"] {
            let c = film_card(&Film::new("https://www.kkphim.com/phim/x", "Phim X", Some(bad.into()), None));
            assert!(!c.contains("background-image"), "{bad}: {c}");
            assert!(c.contains("class=\"ph\">Phim X<"), "{c}");
        }
    }

    #[test]
    fn escaping_and_no_owner_info() {
        let f = Film::new("https://yanhh3d.ee/phim/x?a=1&b=2", "<script>alert(1)</script>", Some("javascript:evil".into()), None);
        let c = film_card(&f);
        assert!(!c.contains("<script>"), "{c}");
        assert!(!c.contains("javascript:"), "{c}");
        let p = page("x", "y").0;
        assert!(!p.contains("maptoan") && !p.contains("1806154") && !p.contains("github"), "{p}");
        assert!(p.contains("/lite/search") && p.contains("/?full=1"));
    }
}
