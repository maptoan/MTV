//! Khóa đăng nhập mã email tự chủ cho hostname công cộng (mtv.toanm.ap.vn qua tunnel).
//! Đường Tailscale nội bộ giữ nguyên: phân biệt bằng Host đã chốt + header Cloudflare
//! (ingress tunnel chỉ khớp mtv.toanm.ap.vn, Host lạ rơi catch-all 404; origin chỉ
//! bind loopback + IP Tailscale nên không ai ngoài tailnet chạm thẳng origin được).
//! Chưa cấu hình khóa gửi thư -> trang đăng nhập báo tạm ngưng, không mở tự do.
//! Panel rà soát 17/12/2026 (2 vai): đặt chỗ trước khi gửi, gửi bất đồng bộ chống
//! lộ timing, CSRF gắn trình duyệt + Origin, cookie __Host-, thu hồi phiên khi
//! đăng xuất, safe_next allowlist, no-store hostname công cộng.

use super::*;
use axum::extract::Form;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub const PUBLIC_HOST: &str = "mtv.toanm.ap.vn";
const SESSION_TTL_SECS: u64 = 24 * 3600;
const CODE_TTL: Duration = Duration::from_secs(600);
const RESEND_COOLDOWN: Duration = Duration::from_secs(60);
const MAX_ATTEMPTS_PER_CODE: u32 = 5;
const MAX_GUESSES_PER_EMAIL_HOUR: usize = 10;
const MAX_CODES_PER_EMAIL: usize = 3;
const MAX_SEND_PER_EMAIL_HOUR: usize = 5;
const MAX_SEND_PER_IP_HOUR: usize = 10;
const MAX_VERIFY_PER_IP_10MIN: usize = 30;
const COOKIE_NAME: &str = "__Host-mtv_session";
const CSRF_COOKIE: &str = "__Host-mtv_csrf";

#[derive(Clone, serde::Deserialize, Default)]
pub struct MailCfg {
    pub provider: Option<String>,
    pub api_key: Option<String>,
    pub from: Option<String>,
}

#[derive(Clone, serde::Deserialize, Default)]
pub struct AuthCfg {
    pub emails: Vec<String>,
    pub mail: Option<MailCfg>,
}

struct CodeEntry {
    hash: [u8; 32],
    exp: Instant,
    attempts: u32,
}

#[derive(Default)]
pub struct AuthState {
    codes: Mutex<HashMap<String, Vec<CodeEntry>>>,
    last_sent: Mutex<HashMap<String, Instant>>,
    sends: Mutex<Vec<(Instant, String, String)>>,   // (lúc, email, ip)
    guesses: Mutex<Vec<(Instant, String)>>,         // (lúc, email) đoán sai
    verifies: Mutex<Vec<(Instant, String)>>,        // (lúc, ip)
    setup_attempts: Mutex<Vec<(Instant, String)>>,  // (lúc, ip) POST setup-mail
    setup_fails: Mutex<Vec<(Instant, String)>>,     // (lúc, ip) token sai
    setup_lock: tokio::sync::Mutex<()>,             // tuần tự hoá nạp khóa
    revoked: Mutex<HashSet<String>>,                // jti đã đăng xuất
    pub mail_status: Mutex<(Option<u64>, Option<String>)>, // (lần gửi ok cuối, lỗi cuối)
}

pub struct Auth {
    emails: Vec<String>,
    mail: Mutex<Option<MailCfg>>,
    cfg_path: std::path::PathBuf,
    secret: Vec<u8>,
    client: reqwest::Client,
    pub state: AuthState,
}

fn rand_bytes(n: usize) -> Vec<u8> {
    use std::io::Read;
    let mut buf = vec![0u8; n];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .expect("/dev/urandom không đọc được: từ chối cấp mã/phiên yếu");
    buf
}

fn hmac(secret: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC nhận khóa mọi độ dài");
    mac.update(msg);
    mac.finalize().into_bytes().into()
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for i in 0..a.len() {
        d |= a[i] ^ b[i];
    }
    d == 0
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn norm_email(s: &str) -> String {
    s.trim().to_ascii_lowercase()
}

impl Auth {
    /// Đọc cấu hình từ MTV_WEB_AUTH_CONFIG (mặc định /var/lib/mtv-web/auth.json).
    /// Thiếu/hỏng -> khóa vẫn bật, đăng nhập báo tạm ngưng (fail-closed).
    pub fn load() -> Arc<Auth> {
        let path = std::env::var("MTV_WEB_AUTH_CONFIG").unwrap_or_else(|_| "/var/lib/mtv-web/auth.json".into());
        #[cfg(unix)]
        if let Ok(md) = std::fs::metadata(&path) {
            use std::os::unix::fs::PermissionsExt;
            if md.permissions().mode() & 0o077 != 0 {
                eprintln!("auth: CẢNH BÁO file cấu hình {path} quyền rộng hơn 600");
            }
        }
        let cfg: AuthCfg = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let mut emails: Vec<String> = cfg.emails.iter().map(|e| norm_email(e)).filter(|e| e.contains('@')).collect();
        emails.sort();
        emails.dedup();
        // Bí mật phiên: file tự sinh cạnh cấu hình, quyền 600, bền qua restart.
        let sp = std::path::Path::new(&path).with_file_name("session-secret");
        let secret = match std::fs::read(&sp) {
            Ok(b) if b.len() >= 32 => b,
            _ => {
                let b = rand_bytes(48);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    match std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&sp)
                        .and_then(|mut f| std::io::Write::write_all(&mut f, &b))
                    {
                        Ok(()) => {}
                        Err(e) => eprintln!("auth: LỖI không ghi được bí mật phiên ({e}); phiên sẽ chết khi restart"),
                    }
                }
                b
            }
        };
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .build()
            .expect("dựng HTTP client gửi thư");
        let auth = Auth { emails, mail: Mutex::new(cfg.mail), cfg_path: std::path::PathBuf::from(&path), secret, client, state: AuthState::default() };
        eprintln!(
            "auth: {} email được phép, gửi thư {}",
            auth.emails.len(),
            if auth.mail_ready() { "đã cấu hình" } else { "CHƯA cấu hình (đăng nhập tạm ngưng)" }
        );
        Arc::new(auth)
    }

    fn allowed(&self, email: &str) -> bool {
        self.emails.iter().any(|a| a == email)
    }

    fn mail_ready(&self) -> bool {
        let guard = self.mail.lock().unwrap();
        let Some(m) = guard.as_ref() else { return false };
        if m.provider.as_deref().map(|p| p.trim().to_ascii_lowercase()).as_deref() != Some("resend") {
            return false;
        }
        let key_ok = m.api_key.as_deref().map(|k| !k.trim().is_empty()).unwrap_or(false);
        // from bắt buộc là domain đã verify; địa chỉ test resend.dev chỉ gửi
        // được cho chủ tài khoản, dùng nó là tự khóa người nhà.
        let from_ok = m.from.as_deref().map(|f| {
            let f = f.trim().to_ascii_lowercase();
            f.contains('@') && !f.contains("resend.dev")
        }).unwrap_or(false);
        key_ok && from_ok
    }

    // CSRF gắn trình duyệt: nonce trong cookie HttpOnly, form chứa HMAC(nonce).
    fn csrf_nonce(&self, cookie_header: Option<&str>) -> Option<String> {
        let raw = cookie_header?;
        let vals: Vec<&str> = raw.split(';').filter_map(|p| p.trim().strip_prefix(&format!("{CSRF_COOKIE}="))).collect();
        if vals.len() != 1 || vals[0].len() != 32 || unhex(vals[0]).is_none() {
            return None;
        }
        Some(vals[0].to_string())
    }

    fn csrf_token(&self, nonce: &str) -> String {
        hex(&hmac(&self.secret, format!("csrf:{nonce}").as_bytes()))
    }

    fn csrf_ok(&self, cookie_header: Option<&str>, tok: &str) -> bool {
        match self.csrf_nonce(cookie_header) {
            Some(n) => ct_eq(tok.as_bytes(), self.csrf_token(&n).as_bytes()),
            None => false,
        }
    }

    fn make_session(&self, email: &str) -> String {
        let exp = now_secs() + SESSION_TTL_SECS;
        let jti = hex(&rand_bytes(16));
        // Payload không lộ email: thẻ HMAC của email.
        let tag = hex(&hmac(&self.secret, format!("email:{email}").as_bytes()));
        let payload = format!("v1.{exp}.{jti}.{tag}");
        format!("{payload}.{}", hex(&hmac(&self.secret, payload.as_bytes())))
    }

    fn parse_session(&self, cookie_header: Option<&str>) -> Option<(String, String)> {
        let raw = cookie_header?;
        let vals: Vec<&str> = raw.split(';').filter_map(|p| p.trim().strip_prefix(&format!("{COOKIE_NAME}="))).collect();
        if vals.len() != 1 {
            return None; // cookie trùng tên: từ chối (chống tossing)
        }
        let val = vals[0];
        let mut it = val.rsplitn(2, '.');
        let sig = unhex(it.next()?)?;
        let payload = it.next()?;
        if !ct_eq(&sig, &hmac(&self.secret, payload.as_bytes())) {
            return None;
        }
        let parts: Vec<&str> = payload.split('.').collect();
        if parts.len() != 4 || parts[0] != "v1" {
            return None;
        }
        let exp: u64 = parts[1].parse().ok()?;
        if exp <= now_secs() {
            return None;
        }
        let jti = parts[2].to_string();
        if self.state.revoked.lock().unwrap().contains(&jti) {
            return None;
        }
        let tag = unhex(parts[3])?;
        for e in &self.emails {
            if ct_eq(&tag, &hmac(&self.secret, format!("email:{e}").as_bytes())) {
                return Some((e.clone(), jti));
            }
        }
        None
    }

    pub fn session_email(&self, cookie_header: Option<&str>) -> Option<String> {
        self.parse_session(cookie_header).map(|(e, _)| e)
    }

    fn code_hash(&self, email: &str, code: &str) -> [u8; 32] {
        hmac(&self.secret, format!("otp:{email}:{code}").as_bytes())
    }

    /// Đặt chỗ + ghi mã TRƯỚC khi gửi (chống race phá trần/cooldown), gửi thư
    /// bất đồng bộ để thời gian phản hồi không lộ email được phép hay không.
    /// Trả về ngay; trang luôn trung tính.
    fn request_code(self: &Arc<Self>, email_raw: &str, ip: &str) {
        let email = norm_email(email_raw);
        if email.len() > 254 || !self.mail_ready() || !self.allowed(&email) {
            return;
        }
        let now = Instant::now();
        let code = {
            let mut sends = self.state.sends.lock().unwrap();
            sends.retain(|(t, _, _)| now.duration_since(*t) < Duration::from_secs(3600));
            if sends.iter().filter(|(_, e, _)| *e == email).count() >= MAX_SEND_PER_EMAIL_HOUR {
                return;
            }
            if sends.iter().filter(|(_, _, i)| i == ip).count() >= MAX_SEND_PER_IP_HOUR {
                return;
            }
            {
                let last = self.state.last_sent.lock().unwrap();
                if let Some(t) = last.get(&email) {
                    if now.duration_since(*t) < RESEND_COOLDOWN {
                        return;
                    }
                }
            }
            // Đặt chỗ ngay trong cùng khóa: đếm lượt gửi + cooldown + mã.
            sends.push((now, email.clone(), ip.to_string()));
            self.state.last_sent.lock().unwrap().insert(email.clone(), now);
            let code = loop {
                let b = rand_bytes(4);
                let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                if n < 4_294_000_000 {
                    break format!("{:06}", n % 1_000_000);
                }
            };
            let mut codes = self.state.codes.lock().unwrap();
            let list = codes.entry(email.clone()).or_default();
            list.retain(|e| e.exp > now);
            list.push(CodeEntry { hash: self.code_hash(&email, &code), exp: now + CODE_TTL, attempts: 0 });
            while list.len() > MAX_CODES_PER_EMAIL {
                list.remove(0);
            }
            code
        };
        let auth = self.clone();
        tokio::spawn(async move {
            let ok = auth.send_mail(&email, &code).await;
            if !ok {
                // Gửi hỏng: gỡ mã vừa đặt (nếu còn), GIỮ sổ gửi/cooldown.
                let h = auth.code_hash(&email, &code);
                if let Some(list) = auth.state.codes.lock().unwrap().get_mut(&email) {
                    list.retain(|e| e.hash != h);
                }
            }
        });
    }

    async fn send_via(&self, mail: &MailCfg, to: &str, subject: &str, text: &str) -> Result<(), String> {
        let (Some(key), Some(from)) = (mail.api_key.as_deref(), mail.from.as_deref()) else {
            return Err("chưa cấu hình khóa gửi thư".into());
        };
        let body = serde_json::json!({ "from": from.trim(), "to": [to], "subject": subject, "text": text });
        let res = self.client.post("https://api.resend.com/emails").bearer_auth(key.trim())
            .header(header::CONTENT_TYPE, "application/json").body(body.to_string()).send().await;
        match res {
            Ok(r) if r.status().is_success() => Ok(()),
            Ok(r) => Err(format!("Resend HTTP {}", r.status().as_u16())),
            Err(e) => Err(format!("lỗi mạng gửi thư: {}", if e.is_timeout() { "timeout" } else { "connect" })),
        }
    }

    async fn send_mail(&self, email: &str, code: &str) -> bool {
        let mail = self.mail.lock().unwrap().clone();
        let Some(mail) = mail else { return false };
        let text = format!("Mã đăng nhập MTV của bạn: {code}\nMã hết hạn sau 10 phút, chỉ dùng một lần cho một thiết bị.\nKhông phải bạn yêu cầu thì bỏ qua thư này.");
        let r = self.send_via(&mail, email, "Mã đăng nhập MTV", &text).await;
        {
            let mut st = self.state.mail_status.lock().unwrap();
            match &r {
                Ok(()) => st.0 = Some(now_secs()),
                Err(e) => st.1 = Some(e.clone()),
            }
        }
        if let Err(e) = &r {
            eprintln!("auth: gửi thư thất bại: {e}");
        }
        r.is_ok()
    }
    fn verify_code(&self, email_raw: &str, code_raw: &str, ip: &str) -> bool {
        let email = norm_email(email_raw);
        let code: String = code_raw.chars().filter(|c| c.is_ascii_digit()).collect();
        if email.len() > 254 || code.len() != 6 {
            return false;
        }
        let now = Instant::now();
        {
            let mut v = self.state.verifies.lock().unwrap();
            v.retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(600));
            if v.len() > 10_000 || v.iter().filter(|(_, i)| i == ip).count() >= MAX_VERIFY_PER_IP_10MIN {
                return false;
            }
            v.push((now, ip.to_string()));
        }
        {
            let g = self.state.guesses.lock().unwrap();
            if g.iter().filter(|(t, e)| *e == email && now.duration_since(*t) < Duration::from_secs(3600)).count() >= MAX_GUESSES_PER_EMAIL_HOUR {
                return false;
            }
        }
        let want = self.code_hash(&email, &code);
        let mut codes = self.state.codes.lock().unwrap();
        let Some(list) = codes.get_mut(&email) else {
            let _ = ct_eq(&want, &[0u8; 32]); // so giả, không lộ timing
            return false;
        };
        list.retain(|e| e.exp > now);
        if let Some(pos) = list.iter().position(|e| ct_eq(&want, &e.hash)) {
            list.remove(pos); // dùng một lần
            return true;
        }
        // Sai: tính lượt cho mọi mã đang sống + ngân sách đoán theo email/giờ,
        // xin mã mới không reset được ngân sách.
        for e in list.iter_mut() {
            e.attempts += 1;
        }
        list.retain(|e| e.attempts < MAX_ATTEMPTS_PER_CODE);
        drop(codes);
        let mut g = self.state.guesses.lock().unwrap();
        g.retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(3600));
        g.push((now, email));
        false
    }
}

/// Yêu cầu qua hostname công cộng (tunnel) hay nội bộ Tailscale?
pub fn is_public(host: &str, headers: &axum::http::HeaderMap) -> bool {
    host == PUBLIC_HOST || headers.contains_key("cf-connecting-ip") || headers.contains_key("cf-ray")
}

pub fn client_ip(headers: &axum::http::HeaderMap) -> String {
    let raw = headers
        .get("cf-connecting-ip")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s.parse::<std::net::IpAddr>().is_ok())
        .unwrap_or_else(|| "unknown".into());
    // IPv6 đếm theo /64 chống xoay địa chỉ trong cùng mạng.
    if let Ok(std::net::IpAddr::V6(v6)) = raw.parse() {
        let s = v6.segments();
        return format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3]);
    }
    raw
}

fn safe_next(next: Option<&str>) -> String {
    let ok = next.map(|n| {
        n.len() <= 512
            && n.starts_with('/')
            && !n.starts_with("//")
            && n.chars().all(|c| c.is_ascii_alphanumeric() || "/_?&=%+.,~-".contains(c))
    }).unwrap_or(false);
    if ok {
        next.unwrap().to_string()
    } else {
        "/".into()
    }
}

fn origin_host(o: &str) -> String {
    // Origin chuẩn là scheme://host[:port], nhưng một số trình duyệt/proxy
    // gửi kèm cổng mặc định hoặc dấu / cuối. Chuẩn hoá trước khi so host.
    let rest = o.trim().split("://").nth(1).unwrap_or("");
    let authority = rest.split('/').next().unwrap_or("");
    let host = authority
        .strip_suffix(":443")
        .or_else(|| authority.strip_suffix(":80"))
        .unwrap_or(authority);
    host.trim_end_matches('.').to_ascii_lowercase()
}

fn origin_ok(headers: &axum::http::HeaderMap) -> bool {
    // Form xuyên trang: Origin (nếu trình duyệt gửi) phải đúng hostname công cộng
    // hoặc host nội bộ đã chốt. Safari iOS 12 gửi Origin cho POST form.
    // Một số trình duyệt trong ứng dụng gửi Origin: null cho form cùng trang
    // (đã gặp thật 17/12/2026 ở /login, giống /setup-mail): chấp nhận
    // null/thiếu vì token CSRF gắn cookie HttpOnly vẫn bắt buộc, trang lạ
    // không đọc được token nên không giả mạo được. Origin host lạ vẫn chặn.
    match headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).map(str::trim) {
        None | Some("null") => true,
        Some(o) => {
            let host = origin_host(o);
            host == PUBLIC_HOST || HOST_OK.contains(&host.as_str())
        }
    }
}

fn login_page(auth: &Auth, csrf: &str, msg: &str, stage_verify: bool, email: &str, next: &str) -> Html<String> {
    let esc = lite::esc;
    let form = if !auth.mail_ready() {
        "<p class=\"warn\">Đăng nhập tạm ngưng: máy chủ chưa cấu hình gửi thư. Thử lại sau.</p>".to_string()
    } else if stage_verify {
        format!(
            "<p>Nếu <b>{}</b> được phép, mã 6 số đã được gửi tới đó. Kiểm tra cả mục Spam. Mã hết hạn sau 10 phút.</p>\
<form method=\"post\" action=\"/login/verify\">\
<input type=\"hidden\" name=\"csrf\" value=\"{csrf}\">\
<input type=\"hidden\" name=\"email\" value=\"{}\">\
<input type=\"hidden\" name=\"next\" value=\"{}\">\
<label for=\"code\">Mã 6 số</label><p><input id=\"code\" type=\"text\" name=\"code\" inputmode=\"numeric\" pattern=\"[0-9]*\" autocomplete=\"one-time-code\" placeholder=\"Mã 6 số\" maxlength=\"12\"></p>\
<p><input type=\"submit\" value=\"Đăng nhập\"></p></form>\
<p class=\"note\"><a href=\"/login?next={}\">Gửi mã khác</a> (cách lần gửi trước ít nhất 60 giây)</p>",
            esc(email),
            esc(email),
            esc(next),
            esc(next)
        )
    } else {
        format!(
            "<form method=\"post\" action=\"/login\">\
<input type=\"hidden\" name=\"csrf\" value=\"{csrf}\">\
<input type=\"hidden\" name=\"next\" value=\"{}\">\
<label for=\"email\">Email</label><p><input id=\"email\" type=\"email\" name=\"email\" autocomplete=\"email\" autocapitalize=\"none\" autocorrect=\"off\" spellcheck=\"false\" placeholder=\"Email của bạn\"></p>\
<p><input type=\"submit\" value=\"Gửi mã đăng nhập\"></p></form>",
            esc(next)
        )
    };
    Html(format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\">\
<meta name=\"theme-color\" content=\"#0b0b0f\">\
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\
<title>Đăng nhập - MTV</title><style>\
*{{-webkit-box-sizing:border-box;box-sizing:border-box}}body{{font-family:-apple-system,Helvetica,Arial,sans-serif;background:#0b0b0f;color:#f5f2ec;margin:0;padding:24px;padding-bottom:calc(24px + env(safe-area-inset-bottom));line-height:1.5}}.box{{max-width:380px;margin:7vh auto;background:#15151c;border:1px solid #262633;border-radius:16px;padding:26px 22px}}.logo{{width:64px;height:64px;margin:0 auto 10px}}.logo svg{{width:64px;height:64px;display:block}}h1{{font-size:24px;margin:0;text-align:center;letter-spacing:2px}}.sub{{color:#a8a29e;text-align:center;margin:6px 0 18px;font-size:14px}}a{{color:#fb923c;display:inline-block;min-height:44px;line-height:44px}}a:focus,input:focus{{outline:2px solid #fb923c;outline-offset:2px}}label{{display:block;margin:12px 0 6px;color:#a8a29e;font-size:14px}}input[type=email],input[type=text]{{width:100%;min-height:48px;padding:11px 12px;font-size:16px;border-radius:10px;border:1px solid #78716c;background:#1c1c26;color:#f5f2ec}}input[name=code]{{text-align:center;font-size:22px;letter-spacing:6px}}input[type=submit]{{width:100%;min-height:48px;padding:11px;font-size:16px;font-weight:700;border-radius:10px;border:0;background:#c2410c;color:#fff;-webkit-appearance:none;cursor:pointer}}.note{{color:#a8a29e;font-size:13px}}.warn{{color:#fb923c}}</style></head><body>\
<div class=\"box\"><div class=\"logo\">{}</div><h1>MTV</h1><p class=\"sub\">Đăng nhập bằng mã gửi tới email của bạn</p>{}{}</div></body></html>",
        theme::LOGO_SVG,
        if msg.is_empty() { String::new() } else { format!("<p class=\"warn\" role=\"alert\">{}</p>", esc(msg)) },
        form
    ))
}

/// Đảm bảo có nonce CSRF: trả (nonce, cookie cần set nếu mới).
fn ensure_csrf(auth: &Auth, headers: &axum::http::HeaderMap) -> (String, Option<String>) {
    let cookie = headers.get(header::COOKIE).and_then(|v| v.to_str().ok());
    match auth.csrf_nonce(cookie) {
        Some(n) => (n, None),
        None => {
            let n = hex(&rand_bytes(16));
            (n.clone(), Some(format!("{CSRF_COOKIE}={n}; Path=/; Max-Age=86400; HttpOnly; Secure; SameSite=Lax")))
        }
    }
}

fn with_csrf_cookie(mut resp: Response, set: Option<String>) -> Response {
    if let Some(c) = set {
        resp.headers_mut().insert(header::SET_COOKIE, c.parse().unwrap());
    }
    resp.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    resp
}

#[derive(Deserialize)]
pub struct LoginForm {
    email: Option<String>,
    code: Option<String>,
    csrf: Option<String>,
    next: Option<String>,
}

pub async fn login_get(State(app): State<App>, headers: axum::http::HeaderMap, Query(q): Query<Q>) -> Response {
    let (nonce, set) = ensure_csrf(&app.auth, &headers);
    let page = login_page(&app.auth, &app.auth.csrf_token(&nonce), "", false, "", &safe_next(q.next.as_deref()));
    with_csrf_cookie(page.into_response(), set)
}

/// Kiểm form đăng nhập; ghi nhật ký lý do từ chối (không ghi giá trị bí mật)
/// để phân biệt Origin lạ với cookie CSRF thiếu/sai khi người dùng báo lỗi.
fn form_ok(auth: &Auth, headers: &axum::http::HeaderMap, cookie: Option<&str>, tok: &str) -> bool {
    let origin = origin_ok(headers);
    let csrf = auth.csrf_ok(cookie, tok);
    if !origin || !csrf {
        // Chỉ log phân loại, không log chuỗi Origin thô (chống chèn log).
        let kind = match headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).map(str::trim) {
            None => "missing",
            Some("null") => "null",
            Some("") => "empty",
            Some(_) if origin => "ok",
            Some(_) => "foreign",
        };
        let cookies = cookie
            .map(|c| c.split(';').filter(|p| p.trim().starts_with(&format!("{CSRF_COOKIE}="))).count())
            .unwrap_or(0);
        eprintln!("auth: form bị chặn origin={kind} csrf_cookies={cookies} csrf_ok={csrf}");
    }
    origin && csrf
}

pub async fn login_post(State(app): State<App>, headers: axum::http::HeaderMap, Form(f): Form<LoginForm>) -> Response {
    let next = safe_next(f.next.as_deref());
    let cookie = headers.get(header::COOKIE).and_then(|v| v.to_str().ok());
    if !form_ok(&app.auth, &headers, cookie, f.csrf.as_deref().unwrap_or("")) {
        let (nonce, set) = ensure_csrf(&app.auth, &headers);
        let page = login_page(&app.auth, &app.auth.csrf_token(&nonce), "Phiên biểu mẫu hết hạn, thử lại.", false, "", &next);
        return with_csrf_cookie((StatusCode::FORBIDDEN, page).into_response(), set);
    }
    let email = f.email.clone().unwrap_or_default();
    app.auth.request_code(&email, &client_ip(&headers));
    // Trung tính + phản hồi ngay (gửi thư bất đồng bộ): không lộ danh sách/timing.
    let nonce = app.auth.csrf_nonce(cookie).unwrap_or_default();
    let page = login_page(&app.auth, &app.auth.csrf_token(&nonce), "", true, email.trim(), &next);
    with_csrf_cookie(page.into_response(), None)
}

pub async fn login_verify(State(app): State<App>, headers: axum::http::HeaderMap, Form(f): Form<LoginForm>) -> Response {
    let next = safe_next(f.next.as_deref());
    let cookie = headers.get(header::COOKIE).and_then(|v| v.to_str().ok());
    if !form_ok(&app.auth, &headers, cookie, f.csrf.as_deref().unwrap_or("")) {
        let (nonce, set) = ensure_csrf(&app.auth, &headers);
        let page = login_page(&app.auth, &app.auth.csrf_token(&nonce), "Phiên biểu mẫu hết hạn, thử lại.", false, "", &next);
        return with_csrf_cookie((StatusCode::FORBIDDEN, page).into_response(), set);
    }
    let email = f.email.clone().unwrap_or_default();
    if app.auth.verify_code(&email, f.code.as_deref().unwrap_or(""), &client_ip(&headers)) {
        let cookie_val = format!(
            "{COOKIE_NAME}={}; Path=/; Max-Age={SESSION_TTL_SECS}; HttpOnly; Secure; SameSite=Lax",
            app.auth.make_session(&norm_email(&email))
        );
        let mut resp = (StatusCode::SEE_OTHER, [(header::LOCATION, next)]).into_response();
        resp.headers_mut().insert(header::SET_COOKIE, cookie_val.parse().unwrap());
        resp.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
        resp
    } else {
        let nonce = app.auth.csrf_nonce(cookie).unwrap_or_default();
        let page = login_page(&app.auth, &app.auth.csrf_token(&nonce), "Mã không đúng hoặc đã hết hạn.", true, email.trim(), &next);
        with_csrf_cookie((StatusCode::UNAUTHORIZED, page).into_response(), None)
    }
}

pub async fn logout(State(app): State<App>, headers: axum::http::HeaderMap) -> Response {
    // Thu hồi thật phía máy chủ theo jti, không chỉ xóa cookie trình duyệt.
    let cookie = headers.get(header::COOKIE).and_then(|v| v.to_str().ok());
    if let Some((_, jti)) = app.auth.parse_session(cookie) {
        app.auth.state.revoked.lock().unwrap().insert(jti);
    }
    let mut resp = (StatusCode::SEE_OTHER, [(header::LOCATION, "/")]).into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        format!("{COOKIE_NAME}=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Lax").parse().unwrap(),
    );
    resp.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    resp
}

// ---------- Nạp khóa gửi thư một lần (/setup-mail) ----------
// Chỉ sống khi file setup-token (cạnh auth.json, quyền 600) tồn tại; token
// ngẫu nhiên 32+ byte sinh trên máy chủ, so hằng thời gian, ghi xong xóa token.
// Khóa chỉ đi qua form POST này, không log, không qua chat.

const MAX_SETUP_PER_IP_10MIN: usize = 10;
const MAX_SETUP_FAIL_GLOBAL_10MIN: usize = 30;
const SETUP_TOKEN_TTL: Duration = Duration::from_secs(3600);

fn setup_token_path(auth: &Auth) -> std::path::PathBuf {
    auth.cfg_path.with_file_name("setup-token")
}

/// None = endpoint đóng (không có file token/hết hạn). Some(bool) = khớp hay không.
fn setup_token_ok(auth: &Auth, given: &str) -> Option<bool> {
    if given.len() > 128 {
        return Some(false);
    }
    let path = setup_token_path(auth);
    let md = match std::fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            eprintln!("auth: setup-mail không đọc được file token ({e}); kiểm tra owner/quyền 600 theo user service");
            return None;
        }
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if !md.file_type().is_file() || md.len() > 256 || md.permissions().mode() & 0o077 != 0 {
            eprintln!("auth: setup-mail file token không đạt (file thường, <=256 byte, quyền 600), endpoint đóng");
            return None;
        }
    }
    if let Ok(mtime) = md.modified() {
        if mtime.elapsed().map(|d| d > SETUP_TOKEN_TTL).unwrap_or(false) {
            eprintln!("auth: setup-mail token hết hạn 60 phút, tự xóa");
            let _ = std::fs::remove_file(&path);
            return None;
        }
    }
    let raw = std::fs::read_to_string(&path).ok()?;
    let want = raw.trim();
    // Đúng định dạng sinh máy: 64 hex (32 byte ngẫu nhiên).
    if want.len() != 64 || unhex(want).is_none() {
        eprintln!("auth: setup-mail token trong file sai định dạng 64 hex, từ chối mọi lượt");
        return Some(false);
    }
    Some(ct_eq(&hmac(&auth.secret, format!("setup:{given}").as_bytes()),
               &hmac(&auth.secret, format!("setup:{want}").as_bytes())))
}

fn setup_blocked(auth: &Auth, ip: &str) -> bool {
    let now = Instant::now();
    let mut v = auth.state.setup_fails.lock().unwrap();
    v.retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(600));
    v.len() >= MAX_SETUP_FAIL_GLOBAL_10MIN || v.iter().filter(|(_, i)| i == ip).count() >= MAX_SETUP_PER_IP_10MIN
}

fn setup_fail(auth: &Auth, ip: &str) {
    eprintln!("auth: setup-mail token sai từ {ip}");
    auth.state.setup_fails.lock().unwrap().push((Instant::now(), ip.to_string()));
}
fn setup_rate_ok(auth: &Auth, ip: &str) -> bool {
    let now = Instant::now();
    let mut v = auth.state.setup_attempts.lock().unwrap();
    v.retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(600));
    if v.len() > 10_000 || v.iter().filter(|(_, i)| i == ip).count() >= MAX_SETUP_PER_IP_10MIN {
        return false;
    }
    v.push((now, ip.to_string()));
    true
}

fn setup_page(token: &str, msg: &str) -> Html<String> {
    Html(format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\">\
<title>Nạp khóa gửi thư - MTV</title><style>\
body{{font-family:-apple-system,Helvetica,Arial,sans-serif;background:#0b0b0f;color:#f5f2ec;margin:0;padding:24px}}\
.box{{max-width:420px;margin:8vh auto;background:#15151c;border:1px solid #262633;border-radius:16px;padding:22px}}\
h1{{font-size:20px;margin:0 0 14px}}label{{display:block;margin:12px 0 4px;color:#bbb;font-size:14px}}\
input[type=password],input[type=email]{{width:100%;box-sizing:border-box;padding:11px;font-size:16px;border-radius:6px;border:1px solid #444;background:#222;color:#eee}}\
input[type=submit]{{width:100%;padding:11px;font-size:16px;border-radius:6px;border:0;background:#ea580c;color:#fff;margin-top:16px}}\
.warn{{color:#fb923c}}</style></head><body><div class=\"box\">\
<h1>Nạp khóa gửi thư (một lần)</h1>{}\
<form method=\"post\" action=\"/setup-mail\" autocomplete=\"off\">\
<input type=\"hidden\" name=\"token\" value=\"{}\">\
<label>Khóa API Resend</label>\
<input type=\"password\" name=\"api_key\" autocomplete=\"off\" autocapitalize=\"none\" autocorrect=\"off\" spellcheck=\"false\" placeholder=\"re_...\">\
<label>Địa chỉ gửi</label>\
<input type=\"email\" name=\"from\" value=\"no-reply@toanm.ap.vn\" autocapitalize=\"none\" autocorrect=\"off\" spellcheck=\"false\">\
<input type=\"submit\" value=\"Lưu khóa và gửi thư thử\" onclick=\"this.disabled=true;this.value=\'Đang gửi thư thử, chờ tối đa 15 giây...\';this.form.submit();\"></form><p style=\"color:#bbb;font-size:13px\">Địa chỉ gửi phải thuộc domain đã verify trên Resend. Khóa sai thì chưa lưu gì, sửa rồi thử lại được.</p></div></body></html>",
        if msg.is_empty() { String::new() } else { format!("<p class=\"warn\">{}</p>", lite::esc(msg)) },
        lite::esc(token)
    ))
}

fn setup_resp(status: StatusCode, body: Html<String>) -> Response {
    let mut resp = (status, body).into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    resp
}

#[derive(Deserialize)]
pub struct SetupQuery {
    token: Option<String>,
}

pub async fn setup_get(State(app): State<App>, headers: axum::http::HeaderMap, Query(q): Query<SetupQuery>) -> Response {
    let token = q.token.as_deref().unwrap_or("");
    let ip = client_ip(&headers);
    if setup_blocked(&app.auth, &ip) {
        return setup_resp(StatusCode::TOO_MANY_REQUESTS, Html("Quá nhiều lượt thử, chờ 10 phút.".into()));
    }
    match setup_token_ok(&app.auth, token) {
        None => setup_resp(StatusCode::NOT_FOUND, Html("Không có trang này".into())),
        Some(true) => setup_resp(StatusCode::OK, setup_page(token, "")),
        Some(false) => {
            setup_fail(&app.auth, &ip);
            setup_resp(StatusCode::FORBIDDEN, Html("Không được phép".into()))
        }
    }
}

#[derive(Deserialize)]
pub struct SetupForm {
    token: Option<String>,
    api_key: Option<String>,
    from: Option<String>,
}

/// Ghi mail vào auth.json giữ nguyên allowlist + trường lạ, nguyên tử, 600.
/// Trả Err(()) nếu không ghi được (token vẫn còn để thử lại).
fn write_mail_cfg(auth: &Auth, api_key: &str, from: &str) -> Result<(), ()> {
    let mut root: serde_json::Value = match std::fs::read_to_string(&auth.cfg_path) {
        Ok(s) => serde_json::from_str(&s).ok().filter(|v: &serde_json::Value| v.is_object()).ok_or(())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({ "emails": auth.emails }),
        Err(_) => return Err(()),
    };
    root["mail"] = serde_json::json!({ "provider": "resend", "api_key": api_key, "from": from });
    let text = serde_json::to_string_pretty(&root).map_err(|_| ())?;
    let tmp = auth.cfg_path.with_file_name(format!(".auth.json.tmp-{}", hex(&rand_bytes(6))));
    {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp).map_err(|_| ())?;
        if std::io::Write::write_all(&mut f, text.as_bytes()).and_then(|_| f.sync_all()).is_err() {
            drop(f);
            let _ = std::fs::remove_file(&tmp);
            return Err(());
        }
    }
    std::fs::rename(&tmp, &auth.cfg_path).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&auth.cfg_path, std::fs::Permissions::from_mode(0o600));
        if let Some(dir) = auth.cfg_path.parent() {
            if let Ok(d) = std::fs::File::open(dir) {
                let _ = d.sync_all();
            }
        }
    }
    Ok(())
}

pub async fn setup_post(State(app): State<App>, headers: axum::http::HeaderMap, Form(f): Form<SetupForm>) -> Response {
    // Tuần tự hoá toàn bộ kiểm -> thư thử -> ghi -> tiêu token (chống race).
    let _guard = app.auth.state.setup_lock.lock().await;
    let token = f.token.as_deref().unwrap_or("");
    let ip = client_ip(&headers);
    if setup_blocked(&app.auth, &ip) {
        return setup_resp(StatusCode::TOO_MANY_REQUESTS, Html("Quá nhiều lượt thử, chờ 10 phút.".into()));
    }
    match setup_token_ok(&app.auth, token) {
        None => return setup_resp(StatusCode::NOT_FOUND, Html("Không có trang này".into())),
        Some(false) => {
            setup_fail(&app.auth, &ip);
            return setup_resp(StatusCode::FORBIDDEN, Html("Không được phép".into()));
        }
        Some(true) => {}
    }
    // Token 64 hex trong form là bí mật năng lực: trang lạ không biết token
    // nên không giả mạo POST được. Một số trình duyệt gửi Origin: null cho
    // form này; chấp nhận null/thiếu Origin, chỉ chặn Origin host lạ rõ ràng.
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).map(str::trim);
    if !matches!(origin, None | Some("null")) && !origin_ok(&headers) {
        eprintln!("auth: setup-mail Origin lạ bị chặn: host={}", origin_host(origin.unwrap_or("")));
        return setup_resp(StatusCode::FORBIDDEN, Html("Không được phép".into()));
    }
    if !setup_rate_ok(&app.auth, &client_ip(&headers)) {
        return setup_resp(StatusCode::TOO_MANY_REQUESTS, setup_page(token, "Quá nhiều lượt thử, chờ 10 phút rồi thử lại."));
    }
    // Dán gãy dòng/thừa khoảng trắng: bỏ mọi whitespace trong khóa.
    let api_key: String = f.api_key.as_deref().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
    let from = f.from.as_deref().unwrap_or("").trim();
    if !(api_key.starts_with("re_") && (11..=200).contains(&api_key.len()) && api_key.chars().all(|c| c.is_ascii_graphic())) {
        return setup_resp(StatusCode::BAD_REQUEST, setup_page(token, "Khóa API không hợp lệ: khóa Resend bắt đầu bằng re_."));
    }
    let from_l = from.to_ascii_lowercase();
    let from_ok = from.len() <= 254 && from.matches('@').count() == 1
        && from.rsplit('@').next().map(|d| d == "toanm.ap.vn" || d.ends_with(".toanm.ap.vn")).unwrap_or(false)
        && !from_l.contains("resend.dev") && from.chars().all(|c| c.is_ascii_graphic());
    if !from_ok {
        return setup_resp(StatusCode::BAD_REQUEST, setup_page(token, "Địa chỉ gửi không hợp lệ: địa chỉ trần, domain đã verify trên Resend."));
    }
    let api_key = api_key.as_str();
    // Gửi thư thử TRƯỚC khi ghi/xóa token: khóa sai/domain chưa verify thì
    // giữ nguyên token + cấu hình cũ để sửa rồi thử lại.
    let Some(test_to) = app.auth.emails.first().cloned() else {
        return setup_resp(StatusCode::INTERNAL_SERVER_ERROR, setup_page(token, "Chưa có email được phép để gửi thư thử."));
    };
    let trial = MailCfg { provider: Some("resend".into()), api_key: Some(api_key.to_string()), from: Some(from.to_string()) };
    if let Err(e) = app.auth.send_via(&trial, &test_to, "Thư thử MTV", "Khóa gửi thư MTV đã nạp thành công. Đây là thư thử.").await {
        eprintln!("auth: setup-mail thư thử thất bại: {e}");
        let hint = if e.contains("401") { "khóa sai hoặc thiếu quyền gửi" }
            else if e.contains("403") { "domain/địa chỉ gửi chưa verify, hoặc khóa giới hạn domain khác" }
            else if e.contains("422") { "địa chỉ gửi sai định dạng" } else { "kiểm tra lại khóa và domain" };
        return setup_resp(StatusCode::BAD_REQUEST, setup_page(token, &format!("Gửi thư thử thất bại ({e}): {hint}. Chưa lưu gì, sửa rồi thử lại.")));
    }
    {
        let mut st = app.auth.state.mail_status.lock().unwrap();
        st.0 = Some(now_secs());
        st.1 = None;
    }
    // Tiêu token bằng rename nguyên tử TRƯỚC khi ghi: crash giữa chừng thì
    // endpoint đóng (fail-closed), ghi hỏng thì rename trả để thử lại.
    let claimed = setup_token_path(&app.auth).with_file_name(format!(".setup-token.claimed-{}", hex(&rand_bytes(6))));
    if std::fs::rename(setup_token_path(&app.auth), &claimed).is_err() {
        eprintln!("auth: setup-mail không tiêu được token (rename), từ chối ghi");
        return setup_resp(StatusCode::INTERNAL_SERVER_ERROR, setup_page(token, "Máy chủ không ghi được cấu hình, thử lại."));
    }
    if write_mail_cfg(&app.auth, api_key, from).is_err() {
        eprintln!("auth: setup-mail ghi cấu hình thất bại, trả token");
        let _ = std::fs::rename(&claimed, setup_token_path(&app.auth));
        return setup_resp(StatusCode::INTERNAL_SERVER_ERROR, setup_page(token, "Máy chủ không ghi được cấu hình, thử lại."));
    }
    let token_deleted = std::fs::remove_file(&claimed).is_ok();
    if !token_deleted {
        eprintln!("auth: CẢNH BÁO setup-mail không xóa được file token, endpoint còn sống");
    }
    *app.auth.mail.lock().unwrap() = Some(MailCfg {
        provider: Some("resend".into()),
        api_key: Some(api_key.to_string()),
        from: Some(from.to_string()),
    });
    eprintln!("auth: setup-mail đã nạp khóa gửi thư, token đã xóa: {token_deleted}");
    setup_resp(StatusCode::OK, Html(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"robots\" content=\"noindex,nofollow,noarchive\"><title>Xong - MTV</title></head>\
<body style=\"font-family:-apple-system,Helvetica,Arial,sans-serif;background:#0b0b0f;color:#f5f2ec;padding:24px\">\
<p>Đã lưu khóa gửi thư và gửi thư thử thành công. Trang nạp khóa đã tự đóng. <a style=\"color:#fb923c\" href=\"/login\">Tới trang đăng nhập</a></p></body></html>".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_auth() -> Arc<Auth> {
        Arc::new(Auth {
            emails: vec!["a@example.com".into()],
            mail: Mutex::new(Some(MailCfg { provider: Some("resend".into()), api_key: Some("test".into()), from: Some("MTV <mtv@mail.example.com>".into()) })),
            cfg_path: std::path::PathBuf::from("/nonexistent/auth.json"),
            secret: b"0123456789abcdef0123456789abcdef".to_vec(),
            client: reqwest::Client::new(),
            state: AuthState::default(),
        })
    }

    #[test]
    fn session_roundtrip_tamper_revoke() {
        let a = test_auth();
        let s = a.make_session("a@example.com");
        assert!(!s.contains("a@example.com"));
        assert_eq!(a.session_email(Some(&format!("x=1; {COOKIE_NAME}={s}"))).as_deref(), Some("a@example.com"));
        let bad = format!("{}{}", &s[..s.len() - 1], if s.ends_with('0') { "1" } else { "0" });
        assert!(a.session_email(Some(&format!("{COOKIE_NAME}={bad}"))).is_none());
        // Cookie trùng tên bị từ chối.
        assert!(a.session_email(Some(&format!("{COOKIE_NAME}={s}; {COOKIE_NAME}={s}"))).is_none());
        // Email ngoài danh sách dù chữ ký đúng cũng bị từ chối.
        let s2 = a.make_session("b@example.com");
        assert!(a.session_email(Some(&format!("{COOKIE_NAME}={s2}"))).is_none());
        // Thu hồi jti giết phiên.
        let (_, jti) = a.parse_session(Some(&format!("{COOKIE_NAME}={s}"))).unwrap();
        a.state.revoked.lock().unwrap().insert(jti);
        assert!(a.session_email(Some(&format!("{COOKIE_NAME}={s}"))).is_none());
    }

    #[test]
    fn code_single_use_attempts_budget() {
        let a = test_auth();
        let insert = |code: &str| {
            a.state.codes.lock().unwrap().entry("a@example.com".into()).or_default().push(CodeEntry {
                hash: a.code_hash("a@example.com", code),
                exp: Instant::now() + CODE_TTL,
                attempts: 0,
            });
        };
        insert("123456");
        assert!(!a.verify_code("a@example.com", "000000", "1.2.3.4"));
        assert!(a.verify_code("a@example.com", "123 456", "1.2.3.4")); // bỏ khoảng trắng
        assert!(!a.verify_code("a@example.com", "123456", "1.2.3.4")); // dùng một lần
        insert("654321");
        for _ in 0..5 {
            assert!(!a.verify_code("a@example.com", "111111", "1.2.3.4"));
        }
        assert!(!a.verify_code("a@example.com", "654321", "1.2.3.4")); // mã chết sau 5 sai
        assert!(!a.verify_code("ngoai@example.com", "654321", "1.2.3.4"));
    }

    #[test]
    fn csrf_bound_to_browser_and_next() {
        let a = test_auth();
        let nonce = hex(&rand_bytes(16));
        let cookie = format!("{CSRF_COOKIE}={nonce}");
        assert!(a.csrf_ok(Some(&cookie), &a.csrf_token(&nonce)));
        assert!(!a.csrf_ok(None, &a.csrf_token(&nonce)));
        assert!(!a.csrf_ok(Some(&cookie), "deadbeef"));
        assert_eq!(safe_next(Some("/lite")), "/lite");
        assert_eq!(safe_next(Some("//evil.example")), "/");
        assert_eq!(safe_next(Some("/\t/evil.example")), "/");
        assert_eq!(safe_next(Some("/%09/evil")), "/%09/evil"); // %09 trong path nội bộ, không thành //
        assert_eq!(safe_next(Some("/x\r\nSet-Cookie: y")), "/");
        assert_eq!(safe_next(Some("https://evil.example")), "/");
        assert_eq!(safe_next(None), "/");
    }

    #[test]
    fn origin_public_host_variants() {
        let check = |o: Option<&str>| {
            let mut h = axum::http::HeaderMap::new();
            if let Some(o) = o {
                h.insert(header::ORIGIN, o.parse().unwrap());
            }
            origin_ok(&h)
        };
        assert!(check(Some("https://mtv.toanm.ap.vn")));
        assert!(check(Some("https://mtv.toanm.ap.vn:443")));
        assert!(check(Some("https://mtv.toanm.ap.vn/")));
        assert!(check(Some("http://100.74.146.4:8080")));
        assert!(check(None));
        // Trình duyệt trong ứng dụng gửi Origin: null cho form cùng trang.
        assert!(check(Some("null")));
        assert!(!check(Some("https://evil.example")));
        assert!(!check(Some("https://mtv.toanm.ap.vn.evil.example")));
        assert_eq!(origin_host("null"), "");
        // Origin null chỉ qua khi token CSRF gắn cookie đúng; token sai vẫn chặn.
        let a = test_auth();
        let nonce = hex(&rand_bytes(16));
        let cookie = format!("{CSRF_COOKIE}={nonce}");
        let mut h = axum::http::HeaderMap::new();
        h.insert(header::ORIGIN, "null".parse().unwrap());
        assert!(form_ok(&a, &h, Some(&cookie), &a.csrf_token(&nonce)));
        assert!(!form_ok(&a, &h, Some(&cookie), "deadbeef"));
        assert!(!form_ok(&a, &h, None, &a.csrf_token(&nonce)));
    }

    #[test]
    fn setup_mail_token_and_write_preserve_allowlist() {
        let dir = std::env::temp_dir().join(format!("mtv-setup-test-{}", hex(&rand_bytes(6))));
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("auth.json");
        std::fs::write(&cfg, r#"{"emails":["a@example.com"],"extra":1}"#).unwrap();
        let mut a = test_auth();
        let auth = Arc::get_mut(&mut a).unwrap();
        auth.cfg_path = cfg.clone();
        // Chưa có file token: endpoint đóng.
        assert_eq!(setup_token_ok(&a, "bat-ky"), None);
        let token = hex(&rand_bytes(32));
        std::fs::write(dir.join("setup-token"), &token).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.join("setup-token"), std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(setup_token_ok(&a, &token), Some(true));
        assert_eq!(setup_token_ok(&a, "sai-token-sai-token-sai-token-0000"), Some(false));
        // Ghi khóa giữ nguyên allowlist + trường lạ.
        write_mail_cfg(&a, "re_testkey123", "no-reply@toanm.ap.vn").unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&cfg).unwrap()).unwrap();
        assert_eq!(v["emails"][0], "a@example.com");
        assert_eq!(v["extra"], 1);
        assert_eq!(v["mail"]["provider"], "resend");
        assert_eq!(v["mail"]["from"], "no-reply@toanm.ap.vn");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&cfg).unwrap().permissions().mode() & 0o777, 0o600);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn login_page_theme_a() {
        let a = test_auth();
        let p = login_page(&a, "csrf", "", false, "", "/").0;
        for ok in ["#0b0b0f", "#c2410c", "<polygon", "/favicon.svg", "autocomplete=\"email\"", "font-size:16px"] {
            assert!(p.contains(ok), "thiếu {ok}");
        }
        assert!(!p.contains("#ea580c;color:#fff") && !p.contains("background:#ea580c"));
        let v = login_page(&a, "csrf", "", true, "a@example.com", "/").0;
        assert!(v.contains("autocomplete=\"one-time-code\"") && v.contains("inputmode=\"numeric\""));
    }

    #[tokio::test]
    async fn outside_email_never_sends_and_cooldown_reserved() {
        let a = test_auth();
        a.request_code("ngoai@example.com", "1.2.3.4");
        assert!(a.state.codes.lock().unwrap().is_empty());
        assert!(a.state.sends.lock().unwrap().is_empty());
    }
}
