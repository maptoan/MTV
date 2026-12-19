//! MTV webapp (Cách A, chỉ qua Tailscale) — axum + conbang-core.
//! Máy chủ chỉ duyệt/tìm/lấy link + proxy metadata (.m3u8/.vtt, token, cap 2MB);
//! segment video đi thẳng CDN → trình duyệt. Bind chỉ loopback + IP Tailscale.

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use cbtv::models::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::future::IntoFuture;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod auth;
mod browse;
mod lite;
mod theme;

const LIVE_SITES: &[&str] = &[
    "https://yanhh3d.ee",
    "https://hoathinh3d.ee",
    "https://hhkungfu.ee",
    "https://phimmois.pro",
    "https://mephim.ddns.net",
    "https://www.kkphim.com",
    "https://vsmov.com",
    "https://sc.k-20.xyz",
    "https://dexter.pw",
];
const DEAD_HOSTS: &[&str] = &["hoathinh3d.pw", "phim.nguonc.com"];
const MAX_PROXY_BYTES: usize = 2 * 1024 * 1024;
const TOKEN_TTL: Duration = Duration::from_secs(2 * 3600);
const TOKEN_CAP: usize = 200;

#[derive(Clone)]
struct TokenEntry {
    url: String,
    referer: String,
    kind: &'static str, // manifest | sub | embed
    exp: Instant,
    created: Instant,
}

#[derive(Clone)]
struct App {
    sem: Arc<tokio::sync::Semaphore>,
    meta_sem: Arc<tokio::sync::Semaphore>,
    tokens: Arc<Mutex<HashMap<String, TokenEntry>>>,
    home_cache: Arc<Mutex<Option<(Instant, Value)>>>,
    browse_cache: Arc<Mutex<HashMap<String, (Instant, Value)>>>,
    bytes: Arc<AtomicU64>,
    auth: Arc<auth::Auth>,
}

fn now_token() -> String {
    let mut buf = [0u8; 16];
    use std::io::Read;
    match std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buf)) {
        Ok(()) => {}
        Err(_) => {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
            buf[..16].copy_from_slice(&t.to_le_bytes()[..16]);
        }
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

impl App {
    fn issue(&self, url: &str, referer: &str, kind: &'static str) -> String {
        let mut m = self.tokens.lock().unwrap();
        m.retain(|_, e| e.exp > Instant::now());
        if let Some((k, _)) = m.iter().find(|(_, e)| e.url == url && e.kind == kind) {
            return k.clone();
        }
        while m.len() >= TOKEN_CAP {
            let oldest = m.iter().min_by_key(|(_, e)| e.created).map(|(k, _)| k.clone());
            match oldest {
                Some(k) => { m.remove(&k); }
                None => break,
            }
        }
        let tok = now_token();
        let ttl = if kind == "embed" { Duration::from_secs(30 * 60) } else { TOKEN_TTL };
        m.insert(tok.clone(), TokenEntry { url: url.into(), referer: referer.into(), kind, exp: Instant::now() + ttl, created: Instant::now() });
        tok
    }
    fn lookup(&self, tok: &str, kind: &str) -> Option<TokenEntry> {
        let m = self.tokens.lock().unwrap();
        m.get(tok).filter(|e| e.kind == kind && e.exp > Instant::now()).cloned()
    }
    async fn permit(&self) -> Result<tokio::sync::OwnedSemaphorePermit, ApiErr> {
        self.permit_from(self.sem.clone()).await
    }
    async fn meta_permit(&self) -> Result<tokio::sync::OwnedSemaphorePermit, ApiErr> {
        self.permit_from(self.meta_sem.clone()).await
    }
    async fn permit_from(&self, sem: Arc<tokio::sync::Semaphore>) -> Result<tokio::sync::OwnedSemaphorePermit, ApiErr> {
        tokio::time::timeout(Duration::from_secs(30), sem.acquire_owned())
            .await
            .map_err(|_| ApiErr::new(StatusCode::SERVICE_UNAVAILABLE, "Máy chủ đang bận, thử lại sau"))?
            .map_err(|_| ApiErr::new(StatusCode::SERVICE_UNAVAILABLE, "Máy chủ đang bận"))
    }
}

struct ApiErr(StatusCode, String);
impl ApiErr {
    fn new(c: StatusCode, m: impl Into<String>) -> Self {
        ApiErr(c, m.into())
    }
    fn bad(m: impl Into<String>) -> Self {
        ApiErr(StatusCode::BAD_REQUEST, m.into())
    }
}
impl IntoResponse for ApiErr {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}
impl From<cbtv::Error> for ApiErr {
    fn from(e: cbtv::Error) -> Self {
        ApiErr(StatusCode::BAD_GATEWAY, cbtv::util::friendly(&e))
    }
}
type ApiResult<T> = Result<T, ApiErr>;

// ---------- Allowlist URL người dùng đưa vào ----------
fn allowed_host(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    if h.parse::<IpAddr>().is_ok() || h == "localhost" || DEAD_HOSTS.contains(&h.as_str()) {
        return false;
    }
    let mut bases: Vec<String> = LIVE_SITES.iter().filter_map(|s| cbtv::site::host_of(s)).collect();
    bases.push("phimmois.fun".into()); // tên cũ, redirect sang .pro
    bases.push("phimapi.com".into());
    bases.iter().any(|b| h == *b || h.ends_with(&format!(".{b}")))
}

fn check_user_url(raw: &str) -> ApiResult<String> {
    let u = url::Url::parse(raw).map_err(|_| ApiErr::bad("Địa chỉ không hợp lệ"))?;
    if u.scheme() != "https" && u.scheme() != "http" {
        return Err(ApiErr::bad("Chỉ nhận http/https"));
    }
    let host = u.host_str().ok_or_else(|| ApiErr::bad("Thiếu tên miền"))?;
    if !allowed_host(host) {
        return Err(ApiErr::new(StatusCode::FORBIDDEN, "Nguồn không nằm trong danh sách cho phép"));
    }
    Ok(raw.to_string())
}

// ---------- Fetch metadata ghim IP (chống SSRF/rebinding ở mọi hop) ----------
async fn fetch_pinned(start: &str, referer: &str) -> ApiResult<(String, Vec<u8>, String)> {
    let mut current = start.to_string();
    for _hop in 0..=5 {
        let u = url::Url::parse(&current).map_err(|_| ApiErr::bad("Địa chỉ đích không hợp lệ"))?;
        if u.scheme() != "https" && u.scheme() != "http" {
            return Err(ApiErr::bad("Chỉ nhận http/https"));
        }
        let host = u.host_str().ok_or_else(|| ApiErr::bad("Thiếu tên miền"))?.to_string();
        let port = u.port_or_known_default().unwrap_or(443);
        if port != 80 && port != 443 {
            return Err(ApiErr::new(StatusCode::FORBIDDEN, "Cổng đích không được phép"));
        }
        let addrs: Vec<SocketAddr> = if let Ok(ip) = host.parse::<IpAddr>() {
            vec![SocketAddr::new(ip, port)]
        } else {
            tokio::net::lookup_host((host.as_str(), port))
                .await
                .map_err(|_| ApiErr::new(StatusCode::BAD_GATEWAY, "Không phân giải được tên miền"))?
                .collect()
        };
        if addrs.is_empty() || !addrs.iter().all(|a| cbtv::net::is_public_ip(a.ip())) {
            return Err(ApiErr::new(StatusCode::FORBIDDEN, "Địa chỉ đích bị chặn (SSRF guard)"));
        }
        let mut builder = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none()).no_proxy()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(20))
            .user_agent(cbtv::http::DEFAULT_UA);
        if host.parse::<IpAddr>().is_err() {
            builder = builder.resolve(&host, addrs[0]);
        }
        let client = builder.build().map_err(|_| ApiErr::new(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi máy khách HTTP"))?;
        // Một số CDN (KKPhim/dexter) trả 404 theo Referer: thử lần lượt Referer tập phim,
        // không Referer, rồi Origin của trang tập.
        let mut resp = None;
        for variant in 0..3 {
            let mut req = client.get(u.clone());
            if variant == 0 && !referer.is_empty() {
                req = req.header(header::REFERER, referer);
            }
            if variant == 2 {
                if let Ok(r) = url::Url::parse(referer) {
                    req = req.header(header::ORIGIN, r.origin().ascii_serialization());
                }
            }
            let r = req.send().await.map_err(|_| ApiErr::new(StatusCode::BAD_GATEWAY, "Không tải được từ nguồn"))?;
            let code = r.status().as_u16();
            resp = Some(r);
            if code != 403 && code != 404 {
                break;
            }
        }
        let resp = resp.unwrap();
        let status = resp.status();
        if status.is_redirection() {
            let loc = resp
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| ApiErr::new(StatusCode::BAD_GATEWAY, "Chuyển hướng thiếu địa chỉ"))?;
            current = u.join(loc).map_err(|_| ApiErr::bad("Chuyển hướng không hợp lệ"))?.to_string();
            continue;
        }
        if !status.is_success() {
            return Err(ApiErr::new(StatusCode::BAD_GATEWAY, format!("Nguồn trả lỗi {}", status.as_u16())));
        }
        let ct = resp.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let mut body: Vec<u8> = Vec::new();
        let mut stream = resp.bytes_stream();
        use futures::StreamExt;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| ApiErr::new(StatusCode::BAD_GATEWAY, "Đứt kết nối khi tải"))?;
            if body.len() + chunk.len() > MAX_PROXY_BYTES {
                return Err(ApiErr::new(StatusCode::BAD_GATEWAY, "Tệp metadata vượt 2 MB"));
            }
            body.extend_from_slice(&chunk);
        }
        return Ok((current, body, ct));
    }
    Err(ApiErr::new(StatusCode::BAD_GATEWAY, "Quá nhiều chuyển hướng"))
}

// ---------- Rewrite .m3u8 + cắt quảng cáo KKPhim phía server (Safari native cũng sạch) ----------
fn is_ad_segment(uri: &str) -> bool {
    // /vN/<32 hex>/segment_NNNN.ts
    let parts: Vec<&str> = uri.split('/').collect();
    parts.windows(3).any(|w| {
        w[0].len() > 1
            && w[0].starts_with('v')
            && w[0][1..].chars().all(|c| c.is_ascii_digit())
            && w[1].len() == 32
            && w[1].chars().all(|c| c.is_ascii_hexdigit())
            && w[2].starts_with("segment_")
            && w[2].ends_with(".ts")
    })
}

fn strip_ads(text: &str) -> String {
    if !text.contains("#EXT-X-DISCONTINUITY") {
        return text.to_string();
    }
    let mut out: Vec<&str> = Vec::new();
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut cur: Option<usize> = None;
    for l in text.lines() {
        if l.starts_with("#EXT-X-DISCONTINUITY") && !l.starts_with("#EXT-X-DISCONTINUITY-SEQUENCE") {
            blocks.push(vec![l]);
            cur = Some(blocks.len() - 1);
        } else if cur.is_some() || l.starts_with("#EXTINF") || (!l.is_empty() && !l.starts_with('#')) {
            if cur.is_none() {
                blocks.push(Vec::new());
                cur = Some(blocks.len() - 1);
            }
            blocks[cur.unwrap()].push(l);
        } else {
            out.push(l);
        }
    }
    for b in blocks {
        let segs: Vec<&&str> = b.iter().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        if !segs.is_empty() && segs.iter().all(|u| is_ad_segment(u)) {
            out.extend(b.iter().filter(|l| l.starts_with("#EXT-X-ENDLIST")));
            continue;
        }
        out.extend(b.iter());
    }
    out.join("\n")
}

fn rewrite_manifest(app: &App, text: &str, final_url: &str, referer: &str) -> String {
    let base = match url::Url::parse(final_url) {
        Ok(b) => b,
        Err(_) => return text.to_string(),
    };
    let stripped = strip_ads(text);
    let mut out: Vec<String> = Vec::new();
    for line in stripped.lines() {
        if line.starts_with('#') {
            // URI="..." trong EXT-X-KEY / EXT-X-MAP / EXT-X-MEDIA
            if let Some(i) = line.find("URI=\"") {
                if let Some(j) = line[i + 5..].find('"') {
                    let uri = &line[i + 5..i + 5 + j];
                    if let Ok(abs) = base.join(uri) {
                        out.push(format!("{}URI=\"{}\"{}", &line[..i], abs, &line[i + 5 + j + 1..]));
                        continue;
                    }
                }
            }
            out.push(line.to_string());
        } else if line.trim().is_empty() {
            out.push(line.to_string());
        } else {
            match base.join(line.trim()) {
                Ok(abs) => {
                    let p = abs.path().to_ascii_lowercase();
                    if p.ends_with(".m3u8") {
                        let tok = app.issue(abs.as_str(), referer, "manifest");
                        out.push(format!("/api/manifest?token={tok}"));
                    } else {
                        out.push(abs.to_string());
                    }
                }
                Err(_) => out.push(line.to_string()),
            }
        }
    }
    out.join("\n")
}

// ---------- API ----------
#[derive(Deserialize)]
struct Q {
    q: Option<String>,
    site: Option<String>,
    url: Option<String>,
    ep: Option<String>,
    server: Option<String>,
    token: Option<String>,
    start: Option<i64>,
    full: Option<String>,
    sub: Option<String>,
    direct: Option<String>,
    next: Option<String>,
    kind: Option<String>,
    genre: Option<String>,
    country: Option<String>,
    year: Option<String>,
    page: Option<i64>,
    cursor: Option<i64>,
    film: Option<String>,
    play: Option<String>,
}

async fn healthz(State(app): State<App>) -> Json<Value> {
    let (last_ok, last_err) = app.auth.state.mail_status.lock().unwrap().clone();
    Json(json!({ "ok": true, "version": cbtv::version(), "bytesServed": app.bytes.load(Ordering::Relaxed),
        "mailLastOkAt": last_ok, "mailLastError": last_err }))
}

async fn api_sites() -> Json<Value> {
    let sites: Vec<Value> = LIVE_SITES
        .iter()
        .map(|s| {
            let host = cbtv::site::host_of(s).unwrap_or_default();
            json!({ "url": s, "host": host, "name": cbtv::site::display_name(&host), "resting": cbtv::feed::resting(&host), "capability": browse::capability(s) })
        })
        .collect();
    Json(json!({ "sites": sites }))
}

async fn api_home(State(app): State<App>) -> ApiResult<Json<Value>> {
    {
        let cache = app.home_cache.lock().unwrap();
        if let Some((at, v)) = &*cache {
            if at.elapsed() < Duration::from_secs(600) {
                return Ok(Json(v.clone()));
            }
        }
    }
    let _p = app.permit().await?;
    let snap = cbtv::home_feed::load(cbtv::home_feed::make_plan(true)).await;
    let rows: Vec<Value> = snap
        .rows
        .iter()
        .filter(|r| !r.cards.is_empty())
        .map(|r| {
            json!({
                "id": r.id, "title": r.title, "more": r.more,
                "cards": r.cards.iter().take(40).map(|c| json!({ "film": c.film, "chip": c.chip, "links": c.links })).collect::<Vec<_>>()
            })
        })
        .collect();
    let v = json!({ "rows": rows, "note": snap.note, "version": env!("CARGO_PKG_VERSION") });
    *app.home_cache.lock().unwrap() = Some((Instant::now(), v.clone()));
    Ok(Json(v))
}

/// Bỏ dấu tiếng Việt + hạ chữ thường, để đối chiếu từ khóa với tiêu đề/slug.
fn fold_text(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' | 'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ầ' | 'Ấ' | 'Ẩ' | 'Ẫ' | 'Ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' | 'È' | 'É' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ề' | 'Ế' | 'Ể' | 'Ễ' | 'Ệ' => 'e',
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' | 'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' | 'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ồ' | 'Ố' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ờ' | 'Ớ' | 'Ở' | 'Ỡ' | 'Ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' | 'Ù' | 'Ú' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ử' | 'Ữ' | 'Ự' => 'u',
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
            'đ' | 'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Một số nguồn (yanhh3d/phimmois) không có kết quả thì trả danh sách phim mới
/// không liên quan. Lọc bỏ: mọi từ khóa (từ 2 ký tự) phải có trong tiêu đề
/// hoặc slug URL. Truy vấn toàn từ ngắn thì giữ nguyên kết quả nguồn.
pub fn filter_search(page: &mut FilmPage, query: &str) {
    let folded = fold_text(query);
    let tokens: Vec<&str> = folded.split(|c: char| !c.is_alphanumeric()).filter(|t| t.len() >= 2).collect();
    if tokens.is_empty() {
        return;
    }
    let keep = |f: &Film| {
        let hay = format!("{} {}", fold_text(&f.title), fold_text(&f.url));
        tokens.iter().all(|t| hay.contains(t))
    };
    page.films.retain(&keep);
    for s in &mut page.sections {
        s.films.retain(&keep);
        // Core đặt tiêu đề "host — N phim" trước khi web lọc phim không liên
        // quan: đếm lại để số trên tiêu đề khớp số thẻ hiện thật.
        if let Some((host, _)) = s.title.split_once(" — ") {
            s.title = format!("{host} — {} phim", s.films.len());
        }
    }
    page.sections.retain(|s| !s.films.is_empty());
}

async fn api_search(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let query = q.q.unwrap_or_default();
    if query.trim().is_empty() || query.len() > 200 {
        return Err(ApiErr::bad("Từ khóa không hợp lệ"));
    }
    let _p = app.permit().await?;
    let mut page = match q.site.as_deref() {
        Some(s) if !s.is_empty() => {
            let s = check_user_url(s)?;
            cbtv::site::search(&query, Some(&s)).await?
        }
        _ => cbtv::site::search_all(&query).await?,
    };
    filter_search(&mut page, &query);
    Ok(Json(serde_json::to_value(page).unwrap_or(json!({}))))
}

async fn api_list(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let url = check_user_url(q.url.as_deref().unwrap_or(""))?;
    let _p = app.permit().await?;
    let page = cbtv::site::list(&url).await?;
    Ok(Json(serde_json::to_value(page).unwrap_or(json!({}))))
}

pub async fn browse_page(app: &App, p: &browse::Params) -> ApiResult<Value> {
    let (url, note) = browse::browse_url(p, LIVE_SITES).map_err(ApiErr::bad)?;
    let key = format!("{}|{}|{}|{}|{}|{}|{}", p.site, p.kind, p.genre, p.country, p.year, p.page, p.cursor);
    {
        let c = app.browse_cache.lock().unwrap();
        if let Some((at, v)) = c.get(&key) {
            let ttl = if v.get("films").and_then(|f| f.as_array()).map(|a| a.is_empty()).unwrap_or(true) { 60 } else { 180 };
            if at.elapsed() < Duration::from_secs(ttl) {
                return Ok(v.clone());
            }
        }
    }
    let _p = app.permit().await?;
    let page = cbtv::site::list(&url).await?;
    let mut films = page.films.clone();
    for sec in &page.sections { films.extend(sec.films.iter().cloned()); }
    // Nguồn HTML không phân trang (capability paginate=false): next_url của
    // trang chủ nguồn không phải trang 2 thật, hasNext phải false nhất quán note.
    let paginate = browse::capability(&p.site).get("paginate").and_then(|v| v.as_bool()).unwrap_or(true);
    let has_next = paginate && page.next_url.is_some() && !films.is_empty();
    let next_cursor = page.next_url.as_deref().and_then(|u| {
        u.split("skip=").nth(1).and_then(|x| x.trim_end_matches(".json").parse::<i64>().ok())
    });
    let v = json!({
        "films": films, "page": p.page, "hasNext": has_next,
        "nextPage": if has_next { Some(p.page + 1) } else { None },
        "nextCursor": next_cursor, "note": note,
        "applied": { "site": p.site, "kind": p.kind, "genre": p.genre, "country": p.country, "year": p.year }
    });
    {
        let mut c = app.browse_cache.lock().unwrap();
        c.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(180));
        if c.len() >= 200 { c.clear(); }
        c.insert(key, (Instant::now(), v.clone()));
    }
    Ok(v)
}

pub fn browse_params(q: &Q) -> browse::Params {
    browse::Params {
        site: q.site.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "https://www.kkphim.com".into()),
        kind: q.kind.clone().unwrap_or_default(),
        genre: q.genre.clone().unwrap_or_default(),
        country: q.country.clone().unwrap_or_default(),
        year: q.year.clone().unwrap_or_default(),
        page: q.page.unwrap_or(1),
        cursor: q.cursor.unwrap_or(0),
    }
}

async fn api_browse(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    Ok(Json(browse_page(&app, &browse_params(&q)).await?))
}

async fn api_film(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let url = check_user_url(q.url.as_deref().unwrap_or(""))?;
    let _p = app.permit().await?;
    let d = cbtv::site::detail(&url).await?;
    Ok(Json(serde_json::to_value(d).unwrap_or(json!({}))))
}

async fn api_related(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let url = check_user_url(q.url.as_deref().unwrap_or(""))?;
    let title = q.q.clone().unwrap_or_default();
    if title.trim().is_empty() || title.len() > 200 { return Ok(Json(json!({"rows":[]}))); }
    let _p = app.permit().await?;
    let rows = cbtv::related::load(&title, &url).await;
    Ok(Json(json!({ "rows": rows })))
}

async fn api_imdb(State(app): State<App>) -> ApiResult<Json<Value>> {
    let _p = app.permit().await?;
    let page = cbtv::imdb_top::page(false).await?;
    Ok(Json(serde_json::to_value(page).unwrap_or(json!({}))))
}

/// Nguồn phát một tập, kèm server dự phòng KKPhim/NguonC như bản app
/// (kk_phim::source) cho trang HTML tự có trình phát (yanhh3d/hoathinh3d/
/// hhkungfu nhúng streamfree — đường proxied không đáng tin). Chỉ gắn khi
/// client gửi film URL hợp lệ và tập thật sự thuộc chi tiết phim đó.
pub async fn episode_source(ep: &str, film: Option<&str>) -> ApiResult<EpisodeSource> {
    if let Some(f) = film.filter(|f| check_user_url(f).is_ok()) {
        if cbtv::kk_phim::applies_to(ep) || cbtv::nguon_c::applies_to(ep) {
            if let Ok(d) = cbtv::site::detail(f).await {
                let found = d.groups.iter().find_map(|g| {
                    g.episodes.iter().find(|e| e.url == ep).map(|e| (g.clone(), e.clone()))
                });
                if let Some((g, e)) = found {
                    if let Ok(s) = cbtv::kk_phim::source(&d, Some(&g), &e).await {
                        return Ok(s);
                    }
                }
            }
        }
    }
    Ok(cbtv::site::source(ep).await?)
}

/// Server mặc định: đường phát được ngay trước — trình phát nhúng của
/// KKPhim/VSMOV, rồi dự phòng KKPhim/NguonC; HLS (bỏ quảng cáo) chọn tay.
pub fn default_server<'a>(servers: &'a [Server]) -> Option<&'a Server> {
    // Autoplay 18/12: embed phimapi đo thật không tự phát dù mọi tham số;
    // HLS do MTV kiểm soát (tự phát, chặn tiếng thì tắt tiếng + nút bật tiếng).
    servers.iter().find(|s| s.kind == "m3u8")
        .or_else(|| servers.iter().find(|s| s.kind.starts_with("kk-")))
        .or_else(|| servers.iter().find(|s| s.kind.starts_with("nc-")))
        .or_else(|| servers.iter().find(|s| s.kind == "embed"))
        .or_else(|| servers.first())
}

async fn api_source(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let ep = check_user_url(q.ep.as_deref().unwrap_or(""))?;
    let _p = app.permit().await?;
    let src = episode_source(&ep, q.film.as_deref()).await?;
    Ok(Json(json!({
        "epUrl": src.ep_url, "servers": src.servers, "pageMode": src.page_mode,
        "directEmbed": src.direct_embed, "next": src.next
    })))
}

pub fn is_streamfree(url: &str) -> bool {
    cbtv::site::host_of(url).map(|h| h == "streamfree.vip" || h.ends_with(".streamfree.vip")).unwrap_or(false)
}

async fn api_resolve(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Json<Value>> {
    let ep = check_user_url(q.ep.as_deref().unwrap_or(""))?;
    let _p = app.permit().await?;
    let src = episode_source(&ep, q.film.as_deref()).await?;
    let want = q.server.clone().unwrap_or_default();
    if src.page_only() || want == EpisodeSource::PAGE_SERVER {
        return Ok(Json(json!({ "mode": "page", "url": ep, "servers": src.servers })));
    }
    let server = src.servers.iter().find(|s| s.kind == want)
        .or_else(|| if want.is_empty() { default_server(&src.servers) } else { src.servers.first() })
        .cloned();
    let video = cbtv::site::video_of(&src, server.as_ref()).await?;
    let m3u8 = url::Url::parse(&video.url).map(|u| u.path().to_ascii_lowercase().ends_with(".m3u8")).unwrap_or(false);
    let is_hls = video.file || video.hls || m3u8;
    let mut subs: Vec<Value> = Vec::new();
    if let Some(s) = &video.subtitle {
        subs.push(json!({ "label": "Phụ đề", "lang": "vi", "token": app.issue(s, &ep, "sub") }));
    }
    for s in &video.subs {
        subs.push(json!({ "label": s.label, "lang": s.lang, "token": app.issue(&s.url, &ep, "sub") }));
    }
    // Dự phòng KKPhim cho nguồn HTML: link HLS của CDN chặn IP máy chủ nên
    // manifest qua máy chủ hỏng; nhúng thẳng trình phát phimapi như tập KKPhim.
    let backup_hls = server.as_ref().map(|s| s.kind.starts_with("kk-") || s.kind.starts_with("nc-")).unwrap_or(false);
    if backup_hls && is_hls && !video.file {
        // HLS thẳng CDN (CORS * đo 18/12 qua IP VN): MTV tự phát được,
        // embed phimapi chờ bấm Play nên chỉ còn là dự phòng chọn tay.
        let tok = app.issue(&video.url, &ep, "manifest");
        return Ok(Json(json!({
            "mode": "hls", "manifestToken": tok, "direct": true, "hlsFull": video.hls,
            "subs": subs, "servers": src.servers, "server": server.map(|s| s.kind)
        })));
    }
    if is_hls && !video.file {
        let tok = app.issue(&video.url, &ep, "manifest");
        let ep_host = cbtv::site::host_of(&ep).unwrap_or_default();
        let direct = ep_host.contains("kkphim") || ep_host.contains("dexter");
        Ok(Json(json!({
            "mode": "hls", "manifestToken": tok, "direct": direct, "hlsFull": video.hls,
            "subs": subs, "servers": src.servers, "server": server.map(|s| s.kind)
        })))
    } else if is_hls {
        Ok(Json(json!({
            "mode": "file", "url": video.url, "subs": subs,
            "servers": src.servers, "server": server.map(|s| s.kind)
        })))
    } else if is_streamfree(&video.url) {
        let tok = app.issue(&video.url, &ep, "embed");
        Ok(Json(json!({
            "mode": "embed", "embedMode": "proxied", "embedToken": tok, "embedUrl": video.url, "epUrl": ep,
            "servers": src.servers, "server": server.map(|s| s.kind)
        })))
    } else if video.url.starts_with("https://") {
        // Nhúng thẳng như /lite (đã chứng minh xem được): qua trang bọc bị CSP
        // sandbox làm origin mờ, trình phát nguồn đen màn hình.
        Ok(Json(json!({
            "mode": "embed", "embedMode": "direct", "embedUrl": video.url, "epUrl": ep,
            "servers": src.servers, "server": server.map(|s| s.kind)
        })))
    } else {
        Ok(Json(json!({ "mode": "page", "url": ep, "servers": src.servers, "server": server.map(|s| s.kind) })))
    }
}

async fn api_manifest(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Response> {
    let e = app
        .lookup(q.token.as_deref().unwrap_or(""), "manifest")
        .ok_or_else(|| ApiErr::new(StatusCode::FORBIDDEN, "Token không hợp lệ hoặc đã hết hạn"))?;
    let _p = app.meta_permit().await?;
    let (final_url, body, _ct) = fetch_pinned(&e.url, &e.referer).await?;
    let text = String::from_utf8_lossy(&body);
    if !text.contains("#EXTM3U") {
        return Err(ApiErr::new(StatusCode::BAD_GATEWAY, "Nguồn không trả danh sách phát HLS"));
    }
    let out = rewrite_manifest(&app, &text, &final_url, &e.referer);
    Ok(([(header::CONTENT_TYPE, "application/vnd.apple.mpegurl"), (header::CACHE_CONTROL, "no-store")], out).into_response())
}

async fn api_sub(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Response> {
    let e = app
        .lookup(q.token.as_deref().unwrap_or(""), "sub")
        .ok_or_else(|| ApiErr::new(StatusCode::FORBIDDEN, "Token không hợp lệ hoặc đã hết hạn"))?;
    let _p = app.meta_permit().await?;
    let (_u, body, _ct) = fetch_pinned(&e.url, &e.referer).await?;
    let text = String::from_utf8_lossy(&body).to_string();
    let out = match text.find("WEBVTT") {
        Some(i) => text[i..].to_string(),
        None => text,
    };
    Ok(([(header::CONTENT_TYPE, "text/vtt; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], out).into_response())
}

// ---------- Trang phát ----------
const HLS_HTML: &str = include_str!("../../../app/src/main/assets/hls.html");
const HLS_LIGHT: &str = include_str!("../../../app/src/main/assets/hls.light.min.js");
const HLS_FULL: &str = include_str!("../../../app/src/main/assets/hls.min.js");
const AGENT_WEB: &str = include_str!("../static/player-agent-web.js");
const SPA: &str = include_str!("../static/index.html");

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes(); let mut out = Vec::new(); let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(n) = u8::from_str_radix(&s[i+1..i+3], 16) { out.push(n); i += 3; continue; }
        }
        out.push(b[i]); i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn urlencoding_decode(s: &str) -> String {
    percent_decode(s)
}

fn js_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()).replace("</", "<\\/")
}

async fn player_hls(State(app): State<App>, Query(q): Query<Q>) -> ApiResult<Html<String>> {
    let tok = q.token.clone().unwrap_or_default();
    let entry = app.lookup(&tok, "manifest").ok_or_else(|| ApiErr::new(StatusCode::FORBIDDEN, "Token không hợp lệ hoặc đã hết hạn"))?;
    // direct=1: CDN chặn IP máy chủ (KKPhim/dexter 404 từ Ashburn) -> trình duyệt
    // người dùng tải manifest thẳng từ CDN (Safari native không cần CORS).
    let src = if q.direct.as_deref() == Some("1") { entry.url.clone() } else { format!("/api/manifest?token={tok}") };
    let full = q.full.as_deref() == Some("1");
    let sub = q.sub.clone().unwrap_or_default();
    let subs_json = if sub.is_empty() {
        "null".to_string()
    } else {
        let items: Vec<String> = sub.split(',').filter_map(|part| {
            let mut it = part.split('|');
            let tok = it.next()?;
            if tok.is_empty() || !tok.chars().all(|c| c.is_ascii_alphanumeric()) { return None; }
            let label = it.next().map(|x| urlencoding_decode(x)).unwrap_or_else(|| "Phụ đề".into());
            let lang = it.next().unwrap_or("vi");
            Some(format!("{{\"u\":{},\"l\":{},\"g\":{}}}", js_str(&format!("/api/sub?token={tok}")), js_str(&label), js_str(lang)))
        }).collect();
        if items.is_empty() { "null".to_string() } else { format!("[{}]", items.join(",")) }
    };
    let html = HLS_HTML
        .replace("{{AGENT}}", AGENT_WEB)
        .replace("{{HLSJS}}", if full { "/assets/hls.min.js" } else { "/assets/hls.light.min.js" })
        .replace("{{SRC}}", &js_str(&src))
        .replace("{{SUB}}", "null")
        .replace("{{SUBS}}", &subs_json)
        .replace("{{SUBI}}", if sub.is_empty() { "-1" } else { "0" })
        .replace("{{SUBD}}", "0")
        .replace("{{FILE}}", "false")
        .replace("{{CAP}}", if full { "true" } else { "false" })
        .replace("{{START}}", &q.start.unwrap_or(0).max(0).to_string());
    Ok(Html(html))
}

fn strip_tag(html: &str, tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let needle = format!("<{tag}");
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    let mut rest_lower = lower.as_str();
    while let Some(i) = rest_lower.find(&needle) {
        out.push_str(&rest[..i]);
        match rest[i..].find('>') {
            Some(j) => {
                rest = &rest[i + j + 1..];
                rest_lower = &rest_lower[i + j + 1..];
            }
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn strip_meta_refresh(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if !lower.contains("http-equiv") || !lower.contains("refresh") {
        return html.to_string();
    }
    // Chỉ gỡ thẻ meta có refresh: quét từng <meta ...> và kiểm tra nội dung.
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let rl = rest.to_ascii_lowercase();
        let Some(i) = rl.find("<meta") else { break };
        let Some(j) = rest[i..].find('>') else { break };
        let tag = &rest[i..i + j + 1];
        out.push_str(&rest[..i]);
        if !tag.to_ascii_lowercase().contains("refresh") {
            out.push_str(tag);
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

async fn player_embed(State(app): State<App>, headers: axum::http::HeaderMap, Query(q): Query<Q>) -> ApiResult<Html<String>> {
    let e = app
        .lookup(q.token.as_deref().unwrap_or(""), "embed")
        .ok_or_else(|| ApiErr::new(StatusCode::FORBIDDEN, "Token không hợp lệ hoặc đã hết hạn"))?;
    // streamfree.vip khóa Referer theo trang nguồn: iframe thẳng từ tên miền MTV
    // bị 400. Máy chủ tải HTML trình phát với Referer trang tập rồi phục vụ lại
    // cùng origin (chèn <base> để tài nguyên tương đối vẫn về streamfree);
    // iframe phía trang cha dùng sandbox không allow-same-origin nên mã của
    // nguồn không chạm được phiên/lịch sử MTV.
    if !is_streamfree(&e.url) {
        return Err(ApiErr::new(StatusCode::FORBIDDEN, "Trình phát này nhúng thẳng, không qua máy chủ"));
    }
    if true {
        let _p = app.meta_permit().await?;
        if let Ok((final_url, body, _ct)) = fetch_pinned(&e.url, &e.referer).await {
            let html = String::from_utf8_lossy(&body).to_string();
            if html.contains("<head") && html.len() < 512 * 1024 {
                let base = url::Url::parse(&final_url)
                    .map(|u| u.origin().ascii_serialization())
                    .unwrap_or_else(|_| "https://streamfree.vip".into());
                let html = strip_tag(&html, "base");
                let html = strip_meta_refresh(&html);
                // App streamfree đọc localStorage ngay khi khởi động: trong
                // iframe sandbox opaque-origin việc đó ném SecurityError và
                // trình phát kẹt vòng xoay (đo 18/12). Chèn shim bộ nhớ +
                // khôi phục đường dẫn /embed/v/<id> mà app dùng để lấy mã phim.
                let vid: String = e.url.rsplit('/').next().unwrap_or("")
                    .chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
                let host = headers.get(header::HOST).and_then(|v| v.to_str().ok())
                    .filter(|h| HOST_OK.contains(h)).unwrap_or("mtv.toanm.ap.vn");
                let scheme = if auth::is_public(host, &headers) { "https" } else { "http" };
                let shim = format!(
                    "<script>(function(){{function mem(){{var m={{}};return{{getItem:function(k){{return k in m?m[k]:null}},setItem:function(k,v){{m[k]=String(v)}},removeItem:function(k){{delete m[k]}},clear:function(){{m={{}}}},key:function(i){{return Object.keys(m)[i]||null}},get length(){{return Object.keys(m).length}}}}}}try{{window.localStorage}}catch(e){{try{{Object.defineProperty(window,'localStorage',{{value:mem()}});Object.defineProperty(window,'sessionStorage',{{value:mem()}})}}catch(x){{}}}}try{{history.replaceState(null,'','{scheme}://{host}/embed/v/{vid}')}}catch(e){{}}}})();</script>"
                );
                let out = html.replacen("<head>", &format!("<head><base href=\"{base}/\">{shim}"), 1);
                let out = if out == html {
                    html.replacen("<head ", &format!("<head><base href=\"{base}/\"><x "), 1)
                } else {
                    out
                };
                return Ok(Html(out));
            }
        }
        // Tải hộ thất bại: rơi về iframe thẳng như cũ (có thể bị khóa Referer).
    }
    Err(ApiErr::new(StatusCode::BAD_GATEWAY, "Không tải hộ được trình phát nguồn"))
}

async fn asset_js(axum::extract::Path(name): axum::extract::Path<String>) -> ApiResult<Response> {
    let body = match name.as_str() {
        "hls.light.min.js" => HLS_LIGHT,
        "hls.min.js" => HLS_FULL,
        _ => return Err(ApiErr::new(StatusCode::NOT_FOUND, "Không có tệp này")),
    };
    Ok(([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=86400")], body).into_response())
}

async fn favicon_svg() -> Response {
    ([(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=86400")], theme::FAVICON_SVG).into_response()
}

async fn manifest_webmanifest() -> Response {
    ([(header::CONTENT_TYPE, "application/manifest+json; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=86400")], theme::MANIFEST).into_response()
}

async fn robots_txt() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], "User-agent: *\nDisallow: /\n").into_response()
}

// ---------- Middleware: đếm byte + log không query/token ----------
const X_ROBOTS_TAG: &str = "noindex, nofollow, noarchive";
const HOST_OK: &[&str] = &["100.74.146.4:8080", "127.0.0.1:8080", "localhost:8080", "oracle-us-exit:8080", "oracle-us-exit.tail69e5d0.ts.net:8443", "oracle-us-exit.tail69e5d0.ts.net", "mtv.toanm.ap.vn"];

/// Header bảo mật cho MỌI phản hồi, kể cả trả sớm 303/401/403.
/// HSTS chỉ host công cộng (https qua Cloudflare), không khóa host nội bộ http.
fn sec_headers(h: &mut axum::http::HeaderMap, path: &str, public: bool) {
    h.insert("x-robots-tag", X_ROBOTS_TAG.parse().unwrap());
    h.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    h.insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    if public {
        h.insert(header::STRICT_TRANSPORT_SECURITY, "max-age=31536000".parse().unwrap());
    }
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        if path.starts_with("/player/embed") {
            "sandbox allow-scripts; default-src 'self' https: data: blob:; script-src 'self' https: 'unsafe-inline' 'unsafe-eval'; style-src 'self' https: 'unsafe-inline'; img-src 'self' https: data: blob:; media-src 'self' https: blob:; connect-src 'self' https:; frame-src https:; worker-src 'self' blob:; base-uri https:; frame-ancestors 'self'; object-src 'none'"
        } else if path.starts_with("/lite") {
            "default-src 'none'; script-src 'none'; style-src 'unsafe-inline'; img-src 'self' https:; media-src 'self' https:; frame-src https: 'self'; connect-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'self'; object-src 'none'"
        } else {
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' https: http: data:; media-src 'self' https: http: blob:; connect-src 'self' https: http:; frame-src 'self' https: http:; frame-ancestors 'self'; worker-src 'self' blob:"
        }
            .parse()
            .unwrap(),
    );
}
async fn meter(State(app): State<App>, req: axum::extract::Request, next: Next) -> Response {
    // Chống DNS-rebinding/drive-by: Host phải đúng tên đã chốt.
    let host = req.headers().get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    if !HOST_OK.contains(&host) {
        let mut resp = (StatusCode::FORBIDDEN, "Host không được phép").into_response();
        sec_headers(resp.headers_mut(), req.uri().path(), false);
        return resp;
    }
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    // Khóa đăng nhập mã email cho hostname công cộng; Tailscale nội bộ giữ nguyên.
    let public = auth::is_public(host, req.headers());
    if public && !matches!(path.as_str(), "/robots.txt" | "/favicon.svg" | "/manifest.webmanifest" | "/login" | "/login/verify" | "/logout" | "/setup-mail") {
        let cookie = req.headers().get(header::COOKIE).and_then(|v| v.to_str().ok());
        if app.auth.session_email(cookie).is_none() {
            let mut resp = if path.starts_with("/api/") || path.starts_with("/player/") || path.starts_with("/assets/") {
                (StatusCode::UNAUTHORIZED, Json(json!({ "error": "Cần đăng nhập" }))).into_response()
            } else {
                let next = path.clone();
                let enc: String = url::form_urlencoded::byte_serialize(next.as_bytes()).collect();
                (StatusCode::SEE_OTHER, [(header::LOCATION, format!("/login?next={enc}"))]).into_response()
            };
            let h = resp.headers_mut();
            sec_headers(h, &path, true);
            h.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
            eprintln!("{} {} {} auth", method, path, resp.status().as_u16());
            return resp;
        }
    }
    let t0 = Instant::now();
    let resp = next.run(req).await;
    let (mut parts, body) = resp.into_parts();
    let bytes = axum::body::to_bytes(body, 8 * 1024 * 1024).await.unwrap_or_default();
    app.bytes.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    parts.headers.insert(header::CONTENT_LENGTH, bytes.len().to_string().parse().unwrap());
    let mut resp = Response::from_parts(parts, axum::body::Body::from(bytes));
    let h = resp.headers_mut();
    sec_headers(h, &path, public);
    if (public || path.starts_with("/lite") || path == "/") && !matches!(path.as_str(), "/favicon.svg" | "/manifest.webmanifest") {
        h.insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    }
    eprintln!("{} {} {} {}ms", method, path, resp.status().as_u16(), t0.elapsed().as_millis());
    resp
}

fn router(app: App) -> Router {
    Router::new()
        .route("/", get(lite::root))
        .route("/lite", get(lite::lite_home))
        .route("/lite/search", get(lite::lite_search))
        .route("/lite/film", get(lite::lite_film))
        .route("/lite/watch", get(lite::lite_watch))
        .route("/lite/browse", get(lite::lite_browse))
        .route("/lite/list", get(lite::lite_list))
        .route("/lite/history", get(lite::lite_history_page))
        .route("/lite/history/clear", get(lite::lite_history_clear))
        .route("/lite/imdb", get(lite::lite_imdb))
        .route("/lite/about", get(lite::lite_about))
        .route("/healthz", get(healthz))
        .route("/robots.txt", get(robots_txt))
        .route("/favicon.svg", get(favicon_svg))
        .route("/manifest.webmanifest", get(manifest_webmanifest))
        .route("/login", get(auth::login_get).post(auth::login_post))
        .route("/login/verify", post(auth::login_verify))
        .route("/logout", get(auth::logout))
        .route("/setup-mail", get(auth::setup_get).post(auth::setup_post))
        .route("/api/sites", get(api_sites))
        .route("/api/home", get(api_home))
        .route("/api/search", get(api_search))
        .route("/api/list", get(api_list))
        .route("/api/browse", get(api_browse))
        .route("/api/film", get(api_film))
        .route("/api/related", get(api_related))
        .route("/api/imdb", get(api_imdb))
        .route("/api/source", get(api_source))
        .route("/api/resolve", get(api_resolve))
        .route("/api/manifest", get(api_manifest))
        .route("/api/sub", get(api_sub))
        .route("/player/hls", get(player_hls))
        .route("/player/embed", get(player_embed))
        .route("/assets/{name}", get(asset_js))
        .layer(middleware::from_fn_with_state(app.clone(), meter))
        .with_state(app)
}

#[tokio::main]
async fn main() {
    let dir = std::env::var_os("CONBANG_DATA_DIR").map(std::path::PathBuf::from);
    cbtv::prefs::load(dir);
    cbtv::net::set_public_only(true);
    cbtv::prefs::set_proxy_on(false);
    // Prefs của riêng máy chủ: chỉ 9 nguồn sống, không endpoint nào sửa prefs.
    cbtv::prefs::set_kk_backup(true);
    cbtv::prefs::set_nc_backup(true);
    cbtv::prefs::set_sites(LIVE_SITES.iter().map(|s| s.to_string()).collect());
    cbtv::prefs::set_base_url(LIVE_SITES[0]);
    cbtv::prefs::flush();

    let app = App {
        sem: Arc::new(tokio::sync::Semaphore::new(4)),
        meta_sem: Arc::new(tokio::sync::Semaphore::new(2)),
        tokens: Arc::new(Mutex::new(HashMap::new())),
        home_cache: Arc::new(Mutex::new(None)),
        browse_cache: Arc::new(Mutex::new(HashMap::new())),
        bytes: Arc::new(AtomicU64::new(0)),
        auth: auth::Auth::load(),
    };
    let binds = std::env::var("MTV_WEB_BIND").unwrap_or_else(|_| "127.0.0.1:8080,100.74.146.4:8080".into());
    let mut servers = Vec::new();
    for b in binds.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let addr: SocketAddr = b.parse().unwrap_or_else(|_| panic!("MTV_WEB_BIND không hợp lệ: {b}"));
        let ip = addr.ip();
        let ok = ip.is_loopback() || matches!(ip, std::net::IpAddr::V4(v4) if v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1]));
        assert!(ok, "Chỉ bind loopback hoặc IP Tailscale (100.64/10): {b}");
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap_or_else(|e| panic!("Không bind được {b}: {e}"));
        eprintln!("mtv-web nghe {addr}");
        servers.push(tokio::spawn(axum::serve(listener, router(app.clone())).into_future()));
    }
    assert!(!servers.is_empty(), "MTV_WEB_BIND trống");
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM");
    tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
    eprintln!("mtv-web dừng");
    for s in servers {
        s.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        assert!(allowed_host("yanhh3d.ee"));
        assert!(allowed_host("www.kkphim.com"));
        assert!(allowed_host("cdn.kkphim.com"));
        assert!(!allowed_host("hoathinh3d.pw"));
        assert!(!allowed_host("phim.nguonc.com"));
        assert!(!allowed_host("169.254.169.254"));
        assert!(!allowed_host("127.0.0.1"));
        assert!(!allowed_host("evilkkphim.com"));
        assert!(check_user_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(check_user_url("http://127.0.0.1:22").is_err());
        assert!(check_user_url("https://yanhh3d.ee/phim/x").is_ok());
    }

    #[tokio::test]
    async fn noindex() {
        assert_eq!(X_ROBOTS_TAG, "noindex, nofollow, noarchive");
        assert!(SPA.contains("<meta name=\"robots\" content=\"noindex,nofollow,noarchive\">"));
        let resp = robots_txt().await;
        assert_eq!(resp.headers()[header::CONTENT_TYPE], "text/plain; charset=utf-8");
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        assert_eq!(&body[..], b"User-agent: *\nDisallow: /\n");
    }

    #[test]
    fn search_filter_drops_unrelated() {
        let mut page = FilmPage {
            films: vec![],
            next_url: None,
            sections: vec![
                FilmSection { title: "yanhh3d".into(), films: vec![Film::new("https://yanhh3d.ee/tien-nghich", "Tiên Nghịch", None, None)] },
                FilmSection { title: "kkphim".into(), films: vec![Film::new("https://www.kkphim.com/phim/sieu-nhan-krrish-3", "Siêu Nhân Krrish 3", None, None)] },
            ],
            skipped_hosts: vec![],
        };
        filter_search(&mut page, "Krrish");
        assert_eq!(page.sections.len(), 1);
        assert_eq!(page.sections[0].films[0].title, "Siêu Nhân Krrish 3");
        let mut page2 = FilmPage {
            films: vec![Film::new("https://yanhh3d.ee/tien-nghich", "Tiên Nghịch", None, None)],
            next_url: None,
            sections: vec![],
            skipped_hosts: vec![],
        };
        filter_search(&mut page2, "tien nghich");
        assert_eq!(page2.films.len(), 1);
        filter_search(&mut page2, "xyzqqq123khongco");
        assert!(page2.films.is_empty());
    }

    #[test]
    fn search_retitle_and_default_server() {
        let mut page = FilmPage {
            films: vec![],
            next_url: None,
            sections: vec![FilmSection {
                title: "yanhh3d.ee — 15 phim".into(),
                films: vec![
                    Film::new("https://yanhh3d.ee/tien-nghich", "Tiên Nghịch", None, None),
                    Film::new("https://yanhh3d.ee/phim-khac", "Phim Khác", None, None),
                ],
            }],
            skipped_hosts: vec![],
        };
        filter_search(&mut page, "Tiên Nghịch");
        assert_eq!(page.sections[0].title, "yanhh3d.ee — 1 phim");
        let kk = vec![Server::new("HLS", "m3u8"), Server::new("Trình phát KKPhim", "embed")];
        assert_eq!(default_server(&kk).unwrap().kind, "m3u8");
        let sf = vec![Server::new("VIETSUB V2", "pro"), Server::new("KKPhim Vietsub", "kk-vs")];
        assert_eq!(default_server(&sf).unwrap().kind, "kk-vs");
    }

    #[test]
    fn strip_and_rewrite() {
        let m = "#EXTM3U\n#EXT-X-TARGETDURATION:6\n#EXTINF:6,\nseg1.ts\n#EXT-X-DISCONTINUITY\n#EXTINF:6,\n/v3/0123456789abcdef0123456789abcdef/segment_0001.ts\n#EXT-X-DISCONTINUITY\n#EXTINF:6,\nseg2.ts\n#EXT-X-ENDLIST\n";
        let s = strip_ads(m);
        assert!(!s.contains("segment_0001"), "{s}");
        assert!(s.contains("seg1.ts") && s.contains("seg2.ts") && s.contains("#EXT-X-ENDLIST"));
        let app = App { sem: Arc::new(tokio::sync::Semaphore::new(4)), meta_sem: Arc::new(tokio::sync::Semaphore::new(2)), tokens: Arc::new(Mutex::new(HashMap::new())), home_cache: Arc::new(Mutex::new(None)), browse_cache: Arc::new(Mutex::new(HashMap::new())), bytes: Arc::new(AtomicU64::new(0)), auth: auth::Auth::load() };
        let r = rewrite_manifest(&app, "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\n720/index.m3u8\n#EXTINF:6,\nseg.ts\n", "https://cdn.example.com/a/master.m3u8", "https://yanhh3d.ee/x");
        assert!(r.contains("/api/manifest?token="), "{r}");
        assert!(r.contains("https://cdn.example.com/a/seg.ts"), "{r}");
    }
}
