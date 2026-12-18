//! Lọc phim theo phân nhóm/thể loại/quốc gia/năm/nguồn — lõi chung bản chính + /lite.
//! URL đích chỉ do máy chủ dựng từ hằng số + slug đã validate theo danh mục của
//! đúng nguồn (chống SSRF). Dữ liệu danh mục lấy từ core, không bịa.

use serde_json::{json, Value};

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Params {
    pub site: String,
    pub kind: String,
    pub genre: String,
    pub country: String,
    pub year: String,
    pub page: i64,
    pub cursor: i64,
}

pub fn current_year() -> i64 {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86400)
        .unwrap_or(0) as i64;
    // civil-from-days (Howard Hinnant)
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 { y + 1 } else { y }
}

fn host(site: &str) -> String {
    cbtv::site::host_of(site).unwrap_or_default()
}

const KK_KINDS: &[(&str, &str)] = &[
    ("phim-le", "Phim lẻ"), ("phim-bo", "Phim bộ"), ("hoat-hinh", "Hoạt hình"),
    ("tv-shows", "TV Shows"), ("phim-chieu-rap", "Phim chiếu rạp"),
    ("phim-thuyet-minh", "Phim thuyết minh"), ("phim-long-tieng", "Phim lồng tiếng"),
];
const MEPHIM_KINDS: &[(&str, &str)] = &[
    ("phim-le", "Phim lẻ"), ("phim-bo", "Phim bộ"), ("hoat-hinh", "Hoạt hình"),
    ("tv-shows", "TV Shows"), ("phim-thuyet-minh", "Phim thuyết minh"),
    ("phim-long-tieng", "Phim lồng tiếng"),
];
const VS_KINDS: &[(&str, &str)] = &[
    ("phim-le", "Phim lẻ"), ("phim-bo", "Phim bộ"), ("hoat-hinh", "Hoạt hình"), ("subteam", "Phim nhóm sub VSMOV"),
];

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(s, l)| (s.to_string(), l.to_string())).collect()
}

/// (slug, nhãn) thể loại của nguồn; slug đúng bộ của nguồn đó.
pub fn genres(site: &str) -> Vec<(String, String)> {
    match host(site).as_str() {
        "kkphim.com" | "mephim.ddns.net" => cbtv::api_site::genre_list().iter().map(|(l, s)| (s.to_string(), l.to_string())).collect(),
        "vsmov.com" => cbtv::api_site::filters(site).0.iter().filter_map(|c| {
            c.url.split("/the-loai/").nth(1).map(|s| (s.split('?').next().unwrap_or(s).to_string(), c.title.clone()))
        }).collect(),
        "dexter.pw" => cbtv::api_site::filters(site).0.iter().filter_map(|c| {
            c.url.split("genre=").nth(1).map(|s| (s.split('&').next().unwrap_or(s).to_string(), c.title.clone()))
        }).collect(),
        "sc.k-20.xyz" => cbtv::api_site::menu_of(site).iter().map(|c| (c.title.clone(), c.title.clone())).collect(),
        _ => Vec::new(),
    }
}

pub fn countries(site: &str) -> Vec<(String, String)> {
    match host(site).as_str() {
        "kkphim.com" | "mephim.ddns.net" => cbtv::api_site::country_list().iter().map(|(l, s)| (s.to_string(), l.to_string())).collect(),
        "vsmov.com" => cbtv::api_site::filters(site).1.iter().filter_map(|c| {
            c.url.split("/quoc-gia/").nth(1).map(|s| (s.split('?').next().unwrap_or(s).to_string(), c.title.clone()))
        }).collect(),
        _ => Vec::new(),
    }
}

pub fn kinds(site: &str) -> Vec<(String, String)> {
    match host(site).as_str() {
        "kkphim.com" => pairs(KK_KINDS),
        "mephim.ddns.net" => pairs(MEPHIM_KINDS),
        "vsmov.com" => pairs(VS_KINDS),
        _ => Vec::new(),
    }
}

pub fn supports_year(site: &str) -> bool {
    host(site) == "kkphim.com"
}

pub fn capability(site: &str) -> Value {
    let list = |v: Vec<(String, String)>| v.iter().map(|(s, l)| json!({ "slug": s, "label": l })).collect::<Vec<_>>();
    let years: Vec<i64> = if supports_year(site) { (1990..=current_year()).rev().collect() } else { Vec::new() };
    json!({
        "kinds": list(kinds(site)),
        "genres": list(genres(site)),
        "countries": list(countries(site)),
        "years": years,
        "paginate": !matches!(host(site).as_str(), "yanhh3d.ee" | "hoathinh3d.ee" | "hhkungfu.ee" | "phimmois.pro"),
    })
}

fn check(v: &str, list: &[(String, String)], what: &str) -> Result<(), String> {
    if v.is_empty() || list.iter().any(|(s, _)| s == v) {
        Ok(())
    } else {
        Err(format!("{what} không hợp lệ với nguồn này."))
    }
}

/// Dựng URL danh sách nguồn thật. Err = thông báo tiếng Việt cho người dùng.
pub fn browse_url(p: &Params, live_sites: &[&str]) -> Result<(String, String), String> {
    if !live_sites.contains(&p.site.as_str()) {
        return Err("Nguồn không hợp lệ.".into());
    }
    if !(1..=500).contains(&p.page) {
        return Err("Số trang không hợp lệ.".into());
    }
    if !(0..=100_000).contains(&p.cursor) {
        return Err("Con trỏ trang không hợp lệ.".into());
    }
    check(&p.kind, &kinds(&p.site), "Phân nhóm")?;
    check(&p.genre, &genres(&p.site), "Thể loại")?;
    check(&p.country, &countries(&p.site), "Quốc gia")?;
    let year: Option<i64> = if p.year.is_empty() {
        None
    } else {
        let y: i64 = p.year.parse().map_err(|_| "Năm không hợp lệ.".to_string())?;
        if !(1990..=current_year()).contains(&y) {
            return Err("Năm không hợp lệ.".into());
        }
        if !supports_year(&p.site) {
            return Err("Nguồn này không hỗ trợ lọc theo năm. Hãy bỏ lọc năm hoặc chọn KKPhim.".into());
        }
        Some(y)
    };
    let site = p.site.trim_end_matches('/');
    let h = host(&p.site);
    let mut note = String::new();
    let url = match h.as_str() {
        "kkphim.com" | "mephim.ddns.net" => {
            // Khuôn core /api/movies/... để fallback KKPhim -> phimapi, origin phim giữ host nguồn.
            let (path, mut q): (String, Vec<String>) = if !p.kind.is_empty() {
                let mut q = Vec::new();
                if !p.genre.is_empty() { q.push(format!("category={}", p.genre)); }
                if !p.country.is_empty() { q.push(format!("country={}", p.country)); }
                (format!("category/{}", p.kind), q)
            } else if !p.genre.is_empty() {
                let mut q = Vec::new();
                if !p.country.is_empty() { q.push(format!("country={}", p.country)); }
                (format!("the-loai/{}", p.genre), q)
            } else if !p.country.is_empty() {
                (format!("quoc-gia/{}", p.country), Vec::new())
            } else {
                ("category/phim-moi-cap-nhat".into(), Vec::new())
            };
            if let Some(y) = year { q.push(format!("year={y}")); }
            q.push(format!("page={}", p.page));
            q.push("limit=24".into());
            format!("{site}/api/movies/{path}?{}", q.join("&"))
        }
        "vsmov.com" => {
            let (path, mut q): (String, Vec<String>) = if p.kind == "hoat-hinh" {
                let mut q = Vec::new();
                if !p.country.is_empty() { q.push(format!("country={}", p.country)); }
                if !p.genre.is_empty() { note = "VSMOV: hoạt hình là thể loại, đã bỏ thể loại phụ.".into(); }
                ("the-loai/hoat-hinh".into(), q)
            } else if !p.kind.is_empty() {
                let mut q = Vec::new();
                if !p.genre.is_empty() { q.push(format!("category={}", p.genre)); }
                if !p.country.is_empty() { q.push(format!("country={}", p.country)); }
                (format!("danh-sach/{}", p.kind), q)
            } else if !p.genre.is_empty() {
                let mut q = Vec::new();
                if !p.country.is_empty() { q.push(format!("country={}", p.country)); }
                (format!("the-loai/{}", p.genre), q)
            } else if !p.country.is_empty() {
                (format!("quoc-gia/{}", p.country), Vec::new())
            } else {
                ("danh-sach/phim-moi-cap-nhat".into(), Vec::new())
            };
            q.push(format!("page={}", p.page));
            format!("{site}/api/{path}?{}", q.join("&"))
        }
        "dexter.pw" => {
            if !p.kind.is_empty() || !p.country.is_empty() {
                return Err("Nguồn này chỉ hỗ trợ lọc thể loại.".into());
            }
            let g = if p.genre.is_empty() { String::new() } else { format!("&genre={}", p.genre) };
            format!("{site}/api/browse?type=movie{g}&page={}&site=dexter", p.page)
        }
        "sc.k-20.xyz" => {
            if !p.kind.is_empty() || !p.country.is_empty() {
                return Err("Nguồn này chỉ hỗ trợ lọc thể loại.".into());
            }
            let g = if p.genre.is_empty() { None } else { Some(p.genre.as_str()) };
            cbtv::stremio::catalog(site, g, None, p.cursor)
        }
        _ => {
            if !p.kind.is_empty() || !p.genre.is_empty() || !p.country.is_empty() || year.is_some() {
                return Err("Nguồn này chưa hỗ trợ lọc. Hãy chọn KKPhim hoặc VSMOV để lọc, hoặc tìm kiếm theo tên phim.".into());
            }
            note = "Nguồn này chỉ hiện trang đầu, chưa phân trang.".into();
            format!("{site}/")
        }
    };
    Ok((url, note))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SITES: &[&str] = &["https://www.kkphim.com", "https://vsmov.com", "https://mephim.ddns.net", "https://dexter.pw", "https://sc.k-20.xyz", "https://yanhh3d.ee"];
    fn p(site: &str) -> Params {
        Params { site: site.into(), page: 1, ..Default::default() }
    }
    #[test]
    fn kk_full_combo_and_empty_kind() {
        let mut a = p(SITES[0]);
        a.kind = "phim-bo".into(); a.genre = "hanh-dong".into(); a.country = "han-quoc".into(); a.year = "2024".into();
        assert_eq!(browse_url(&a, SITES).unwrap().0, "https://www.kkphim.com/api/movies/category/phim-bo?category=hanh-dong&country=han-quoc&year=2024&page=1&limit=24");
        let mut b = p(SITES[0]);
        b.genre = "hanh-dong".into(); b.year = "2024".into();
        assert!(browse_url(&b, SITES).unwrap().0.contains("/the-loai/hanh-dong?year=2024"));
        let mut c = p(SITES[0]);
        c.year = "2024".into();
        assert!(browse_url(&c, SITES).unwrap().0.contains("category/phim-moi-cap-nhat?year=2024"));
    }
    #[test]
    fn rejects_bad() {
        let mut a = p(SITES[0]);
        a.genre = "phim-18".into();
        assert!(browse_url(&a, SITES).is_err());
        let mut b = p(SITES[1]);
        b.year = "2024".into();
        assert!(browse_url(&b, SITES).is_err());
        let mut c = p(SITES[0]);
        c.genre = "../etc".into();
        assert!(browse_url(&c, SITES).is_err());
        let mut d = p("https://evil.example");
        d.page = 1;
        assert!(browse_url(&d, SITES).is_err());
        let mut e = p(SITES[5]);
        e.kind = "phim-le".into();
        assert!(browse_url(&e, SITES).is_err());
        assert!(!genres(SITES[0]).iter().any(|(s, _)| s == "phim-18"));
    }
    #[test]
    fn vs_dexter_k20() {
        let mut a = p(SITES[1]);
        a.kind = "phim-bo".into(); a.genre = "kiem-hiep".into();
        assert!(browse_url(&a, SITES).unwrap().0.contains("/api/danh-sach/phim-bo?category=kiem-hiep"));
        let mut b = p(SITES[3]);
        b.genre = "28".into();
        assert!(browse_url(&b, SITES).unwrap().0.contains("genre=28"));
        let mut c = p(SITES[4]);
        c.genre = "Kiếm Hiệp".into(); c.cursor = 30;
        assert!(browse_url(&c, SITES).unwrap().0.contains("skip=30"));
    }
}
