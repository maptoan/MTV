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

fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\">\
<title>{} - MTV</title><style>\
body{{font-family:-apple-system,Helvetica,Arial,sans-serif;background:#111;color:#eee;margin:0;padding:10px}}\
a{{color:#ffb26b;text-decoration:none}}h1{{font-size:20px}}h2{{font-size:16px;margin:18px 0 8px}}\
.grid{{overflow:hidden;font-size:0;max-width:1280px;margin:0 auto}}.card{{display:inline-block;vertical-align:top;width:31.33%;margin:1%;background:#1d1d1d;border-radius:8px;overflow:hidden;font-size:13px}}\
.poster{{position:relative;padding-top:150%;background:#222}}.poster img{{position:absolute;top:0;left:0;width:100%;height:100%;object-fit:cover;object-position:center top;display:block}}.poster.noimg span{{position:absolute;top:45%;left:0;right:0;text-align:center;color:#888;padding:0 6px;font-size:13px}}\
.card .t{{padding:6px;font-size:13px;height:32px;line-height:16px;overflow:hidden}}@media(min-width:600px){{.card{{width:23%}}}}@media(min-width:900px){{.card{{width:18%}}}}@media(min-width:1200px){{.card{{width:14.66%}}}}select{{font-size:16px;padding:8px;border-radius:6px;border:1px solid #444;background:#222;color:#eee;max-width:46%;margin:2px}}\
input[type=text]{{width:70%;padding:9px;font-size:16px;border-radius:6px;border:1px solid #444;background:#222;color:#eee}}\
input[type=submit]{{padding:9px 14px;font-size:16px;border-radius:6px;border:0;background:#ea580c;color:#fff}}\
.ep{{display:inline-block;margin:4px;padding:8px 12px;background:#262626;border-radius:6px}}\
video,iframe{{width:100%;background:#000;border:0}}video{{max-height:70vh}}iframe{{height:60vh}}\
.note{{color:#bbb;font-size:13px}}.warn{{color:#ffb26b;font-size:14px}}\
.top a{{margin-right:14px;font-size:14px}}</style></head><body>\
<div class=\"top\"><a href=\"/lite\"><b>MTV nhẹ</b></a><a href=\"/?full=1\">Bản đầy đủ</a><a href=\"/logout\">Đăng xuất</a></div>\
<form action=\"/lite/search\" method=\"get\" style=\"margin:12px 0\">\
<input type=\"text\" name=\"q\" placeholder=\"Tìm phim...\"> <input type=\"submit\" value=\"Tìm\"></form>\
{}</body></html>",
        esc(title),
        body
    ))
}

fn film_card(f: &Film) -> String {
    let poster = f.poster.as_deref().filter(|p| p.starts_with("https://")).unwrap_or("");
    let img = if poster.is_empty() {
        format!("<div class=\"poster noimg\"><span>{}</span></div>", esc(&f.title.chars().take(40).collect::<String>()))
    } else {
        format!("<div class=\"poster\"><img loading=\"lazy\" decoding=\"async\" src=\"{}\" alt=\"\" referrerpolicy=\"no-referrer\"></div>", esc(poster))
    };
    format!(
        "<div class=\"card\"><a href=\"/lite/film?url={}\">{}<div class=\"t\">{}</div></a></div>",
        enc(&f.url),
        img,
        esc(&f.title)
    )
}

fn err_page(msg: &str) -> Response {
    err_status(StatusCode::BAD_GATEWAY, msg)
}

fn err_status(code: StatusCode, msg: &str) -> Response {
    (code, page("Lỗi", &format!("<p class=\"warn\">{}</p><p><a href=\"/lite\">Về trang chủ</a></p>", esc(msg)))).into_response()
}

pub async fn lite_home(State(app): State<App>) -> Response {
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
    let form = filter_form(&browse::Params { site: "https://www.kkphim.com".into(), page: 1, ..Default::default() });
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
    match cbtv::site::search_all(&query).await {
        Ok(mut page_data) => {
            super::filter_search(&mut page_data, &query);
            let mut body = format!("<h1>Kết quả: {}</h1>", esc(&query));
            if !page_data.skipped_hosts.is_empty() {
                body.push_str(&format!("<p class=\"note\">Nguồn đang nghỉ, đã bỏ qua: {}</p>", esc(&page_data.skipped_hosts.join(", "))));
            }
            let total: usize = page_data.films.len() + page_data.sections.iter().map(|s| s.films.len()).sum::<usize>();
            if total == 0 {
                body.push_str("<p class=\"warn\">Không tìm thấy phim nào.</p>");
            }
            if !page_data.films.is_empty() {
                body.push_str("<div class=\"grid\">");
                for f in &page_data.films {
                    body.push_str(&film_card(f));
                }
                body.push_str("</div>");
            }
            for s in &page_data.sections {
                body.push_str(&format!("<h2>{}</h2><div class=\"grid\">", esc(&s.title)));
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
            if let Some(p) = d.poster.as_deref().filter(|p| p.starts_with("https://")) {
                body.push_str(&format!("<img src=\"{}\" style=\"max-width:180px;border-radius:8px\" alt=\"\" referrerpolicy=\"no-referrer\">", esc(p)));
            }
            if let Some(desc) = &d.description {
                let short: String = desc.chars().take(600).collect();
                body.push_str(&format!("<p class=\"note\">{}</p>", esc(&short)));
            }
            if d.groups.is_empty() {
                body.push_str("<p class=\"warn\">Nguồn chưa có danh sách tập cho phim này.</p>");
            }
            for g in &d.groups {
                body.push_str(&format!("<h2>{}</h2>", esc(&g.name)));
                for ep in g.episodes.iter().take(300) {
                    body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}\">{}</a>", enc(&ep.url), enc(&url), esc(&ep.title)));
                }
            }
            page(&d.title, &body).into_response()
        }
        Err(e) => err_page(&cbtv::util::friendly(&e)),
    }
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
    // Tập trước/tiếp theo trong cùng nhóm tập (link thường, không JS).
    if let Some(f) = &film {
        if let Ok(d) = cbtv::site::detail(f).await {
            body.push_str(&format!("<p><a href=\"/lite/film?url={}\">← {}</a></p>", enc(f), esc(&d.title)));
            for g in &d.groups {
                if let Some(i) = g.episodes.iter().position(|e| e.url == ep) {
                    body.push_str("<p>");
                    if i > 0 {
                        let p = &g.episodes[i - 1];
                        body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}\">← Tập trước ({})</a>", enc(&p.url), enc(f), esc(&p.title)));
                    }
                    if i + 1 < g.episodes.len() {
                        let n = &g.episodes[i + 1];
                        body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}\">Tập tiếp theo ({}) →</a>", enc(&n.url), enc(f), esc(&n.title)));
                    }
                    body.push_str("</p>");
                    break;
                }
            }
        }
    }
    if src.servers.len() > 1 {
        body.push_str("<p class=\"note\">Đổi máy chủ phát: ");
        for s in &src.servers {
            body.push_str(&format!("<a class=\"ep\" href=\"/lite/watch?ep={}&amp;film={}&amp;server={}\">{}</a>", enc(&ep), enc(film.as_deref().unwrap_or("")), enc(&s.kind), esc(&s.label)));
        }
        body.push_str("</p>");
    }
    let want = q.server.clone().unwrap_or_default();
    if src.page_only() || want == EpisodeSource::PAGE_SERVER {
        body.push_str(&format!(
            "<p class=\"warn\">Nguồn này chỉ có trình phát của trang gốc, có thể kèm quảng cáo.</p>\
<iframe src=\"{}\" sandbox=\"allow-scripts allow-presentation\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe>",
            esc(&ep)
        ));
        return page("Xem phim", &body).into_response();
    }
    let ep_host0 = cbtv::site::host_of(&ep).unwrap_or_default();
    // Không phát HLS gốc (Android/Chrome desktop): mặc định máy chủ nhúng trước,
    // HLS vẫn chọn tay được ở hàng đổi máy chủ. Safari giữ HLS trước, trừ VSMOV
    // và nguồn HTML có dự phòng KKPhim (streamfree proxied không đáng tin).
    let has_backup = src.servers.iter().any(|s| s.kind.starts_with("kk-") || s.kind.starts_with("nc-"));
    let prefer_embed = want.is_empty() && (!can_hls || ep_host0.contains("vsmov") || has_backup);
    let server = src.servers.iter().find(|s| s.kind == want)
        .or_else(|| if prefer_embed { super::default_server(&src.servers) } else { None })
        .or_else(|| src.servers.first()).cloned();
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
<iframe src=\"https://player.phimapi.com/player/?url={enc_url}\" sandbox=\"allow-scripts allow-same-origin allow-presentation\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe>"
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
        let track = video.subtitle.as_ref().map(|u| format!("<track kind=\"subtitles\" srclang=\"vi\" label=\"Phụ đề\" src=\"/api/sub?token={}\" default>", app.issue(u, &ep, "sub"))).unwrap_or_default();
        if !can_hls {
            let has_embed = src.servers.len() > 1 && src.servers.iter().any(|s| s.kind.contains("embed"));
            body.push_str(if has_embed {
                "<p class=\"warn\">Trình duyệt này không phát trực tiếp định dạng HLS. Hãy đổi máy chủ phát phía trên sang trình phát nhúng, hoặc mở <a href=\"/?full=1\">bản đầy đủ</a>.</p>"
            } else {
                "<p class=\"warn\">Trình duyệt này không phát trực tiếp định dạng HLS. Hãy mở <a href=\"/?full=1\">bản đầy đủ</a> để xem phim này.</p>"
            });
        }
        body.push_str(&format!("<video controls playsinline webkit-playsinline preload=\"metadata\" referrerpolicy=\"no-referrer\" src=\"{}\">{}</video>", esc(&vsrc), track));
        if ep_host.contains("vsmov") {
            body.push_str("<p class=\"warn\">Nguồn này dùng đoạn phim ngụy trang, Safari đời cũ thường không phát được. Hãy thử máy chủ phát khác hoặc bản đầy đủ trên máy mới.</p>");
        }
        body.push_str(&format!(
            "<p class=\"note\">Không phát được? <a href=\"/lite/watch?ep={}&amp;direct=1\">Thử tải thẳng từ nguồn</a> hoặc đổi máy chủ phát phía trên.</p>",
            enc(&ep)
        ));
    } else if is_hls {
        body.push_str(&format!("<video controls playsinline webkit-playsinline preload=\"metadata\" referrerpolicy=\"no-referrer\" src=\"{}\"></video>", esc(&video.url)));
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
<iframe src=\"{}\" sandbox=\"{}\" allow=\"autoplay; fullscreen; encrypted-media\" referrerpolicy=\"no-referrer\" allowfullscreen></iframe>",
            esc(&ep),
            esc(&isrc),
            sandbox
        ));
    }
    page("Xem phim", &body).into_response()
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

pub fn filter_form(p: &browse::Params) -> String {
    let sites: Vec<(String, String)> = LIVE_SITES.iter().map(|s| (s.to_string(), cbtv::site::display_name(&cbtv::site::host_of(s).unwrap_or_default()))).collect();
    let years: Vec<(String, String)> = if browse::supports_year(&p.site) {
        (1990..=browse::current_year()).rev().map(|y| (y.to_string(), y.to_string())).collect()
    } else { Vec::new() };
    format!(
        "<form action=\"/lite/browse\" method=\"get\" style=\"margin:10px 0\">\
<h2>Lọc phim</h2>{}{}{}{}{}\
<input type=\"submit\" value=\"Lọc\"> <a href=\"/lite\">Xóa lọc</a></form>",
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
    let form = filter_form(&p);
    match browse_page(&app, &p).await {
        Ok(v) => {
            let films: Vec<Film> = serde_json::from_value(v.get("films").cloned().unwrap_or(Value::Null)).unwrap_or_default();
            let src_name = cbtv::site::display_name(&cbtv::site::host_of(&p.site).unwrap_or_default());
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
