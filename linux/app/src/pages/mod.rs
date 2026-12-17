//! Các trang nội dung (bên phải menu). Trang tự tải dữ liệu (start), hiện "Đang tải…" / lỗi kèm nút thử lại.
//! Bản Windows: UI/Page.cs + UI/Pages.cs…

use crate::app::app;
use crate::keynav::{self, Dir};
use crate::ui;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub mod detail;
pub mod history;
pub mod home;
pub mod home_mix;
pub mod home_rows;
pub mod home_tv;
pub mod lists;
pub mod profiles_page;
pub mod proxy;
pub mod settings;
pub mod sites;
pub mod tv;
pub mod sync_page;

pub struct PageBase {
    pub scroller: gtk::ScrolledWindow,
    pub body: gtk::Box,
    pub menu_key: RefCell<String>,
    /// Mục đang chọn lúc rời trang (quay lại thì chọn lại).
    pub last_focus: RefCell<Option<gtk::Widget>>,
    /// Thứ tự của mục đó trong trang (trang dựng lại lúc quay về thì ô cũ mất — chọn ô cùng chỗ).
    pub last_index: Cell<Option<usize>>,
    /// Ô dùng lại qua các lần dựng (ô chữ, lưới kết quả…) — xem keep().
    kept: RefCell<Vec<gtk::Widget>>,
    token: Cell<u64>,
}

/// Bản debug: ghi khi một trang được giải phóng (kiểm App::discard — trang rời ngăn trang phải được giải phóng, không nằm mãi).
#[cfg(debug_assertions)]
impl Drop for PageBase {
    fn drop(&mut self) {
        cbtv::log::d("page", &format!("giải phóng trang «{}»", self.menu_key.borrow()));
    }
}

impl PageBase {
    pub fn new(menu_key: &str) -> PageBase {
        let (scroller, body) = ui::scroller();
        PageBase { scroller, body, menu_key: RefCell::new(menu_key.to_string()), last_focus: RefCell::new(None), last_index: Cell::new(None), kept: RefCell::new(Vec::new()), token: Cell::new(0) }
    }

    /// Lần tải mới (kết quả của lần tải cũ về muộn thì bỏ).
    pub fn next_token(&self) -> u64 {
        self.token.set(self.token.get() + 1);
        self.token.get()
    }

    pub fn token(&self) -> u64 {
        self.token.get()
    }

    /// Ô trang giữ lại để gắn vào lần dựng sau (giữ chữ đang gõ). Bắt buộc đăng ký: clear() gỡ hàng cũ khỏi trang, hàng không còn
    /// ai giữ thì GTK huỷ nó cùng mọi ô con — ô chữ bị huỷ là mất chữ (lỗi trang Proxy: đọc link ss:// xong các ô trống trơn).
    pub fn keep(&self, w: &impl IsA<gtk::Widget>) {
        let w = w.clone().upcast::<gtk::Widget>();
        let mut k = self.kept.borrow_mut();
        if !k.contains(&w) {
            k.push(w);
        }
    }

    /// Trang đã ra khỏi ngăn trang (App::discard): huỷ từng ô (cả ô giữ lại đang không gắn vào trang), từ lá lên gốc — huỷ ô
    /// thì GTK gỡ các hàm bấm / phím đã gắn vào ô, các hàm đó giữ Rc tới chính trang (vòng tham chiếu, trang không bao giờ được
    /// giải phóng). Huỷ riêng gốc (scroller) không đủ: GTK3 không huỷ lan xuống thân trang mà Rust còn giữ.
    pub fn teardown(&self) {
        fn destroy_tree(w: &gtk::Widget) {
            if let Some(c) = w.downcast_ref::<gtk::Container>() {
                for ch in c.children() {
                    destroy_tree(&ch);
                }
            }
            // SAFETY: trang đã ra khỏi cửa sổ, không còn ai gắn / dùng cây ô này
            unsafe { w.destroy() };
        }
        let kept: Vec<gtk::Widget> = self.kept.borrow_mut().drain(..).collect();
        for w in &kept {
            destroy_tree(w);
        }
        destroy_tree(self.scroller.upcast_ref());
        destroy_tree(self.body.upcast_ref());
        self.last_focus.borrow_mut().take();
    }

    pub fn clear(&self) {
        for w in self.kept.borrow().iter() {
            if let Some(p) = w.parent().and_then(|p| p.downcast::<gtk::Container>().ok()) {
                p.remove(w);
            }
        }
        ui::clear(&self.body);
    }

    pub fn add(&self, w: &impl IsA<gtk::Widget>) {
        self.body.pack_start(w, false, false, 0);
        w.show_all();
    }

    pub fn loading(&self, text: &str) {
        self.clear();
        let p = ui::vbox(14.0);
        p.set_halign(gtk::Align::Center);
        p.set_margin_top(crate::css::px(140.0));
        let bar = gtk::ProgressBar::new();
        bar.set_size_request(crate::css::px(260.0), -1);
        p.pack_start(&bar, false, false, 0);
        let l = ui::dim(text);
        l.set_halign(gtk::Align::Center);
        p.pack_start(&l, false, false, 0);
        // thanh chạy qua lại (không biết trước thời gian)
        let weak = bar.downgrade();
        glib::timeout_add_local(std::time::Duration::from_millis(120), move || match weak.upgrade() {
            Some(b) if b.is_visible() || b.parent().is_some() => {
                b.pulse();
                glib::ControlFlow::Continue
            }
            _ => glib::ControlFlow::Break,
        });
        self.add(&p);
    }

    pub fn show_error(&self, message: &str, retry: Rc<dyn Fn()>) {
        self.clear();
        let t = ui::label("Không tải được", &["big"], true);
        t.set_margin_top(crate::css::px(60.0));
        t.set_margin_bottom(crate::css::px(10.0));
        self.add(&t);
        let m = ui::dim(message);
        m.set_margin_bottom(crate::css::px(20.0));
        self.add(&m);
        let r = retry.clone();
        let row = ui::row(&[
            ui::pill("↻  Thử lại", move || r()).upcast(),
            ui::pill("🌐  Đổi trang phim", || app().show_root(crate::pages::sites::new())).upcast(),
        ]);
        self.add(&row);
        let body = self.body.clone();
        ui::after(50, move || {
            if let Some(f) = keynav::first(body.upcast_ref()) {
                keynav::focus_and_show(&f);
            }
        });
    }
}

pub trait Page {
    fn base(&self) -> &PageBase;

    /// Gọi khi trang được mở (tải dữ liệu).
    fn start(self: Rc<Self>);

    /// Quay lại trang này (từ trang sau / trình phát).
    fn returned(self: Rc<Self>) {}

    /// Mục chọn đầu tiên khi bấm phím mũi tên lần đầu.
    fn first_target(&self) -> Option<gtk::Widget> {
        keynav::first(self.base().body.upcast_ref())
    }

    /// Không còn mục nào theo hướng ▲ / ▼: cuộn hết lên / xuống.
    fn scroll_edge(&self, dir: Dir) {
        let adj = self.base().scroller.vadjustment();
        if dir == Dir::Up {
            adj.set_value(adj.lower());
        } else {
            adj.set_value(adj.upper() - adj.page_size());
        }
    }

    /// Trang có ô nhập (đồng bộ xong thì không dựng lại kẻo mất chữ đang gõ).
    fn has_input(&self) -> bool {
        false
    }
}

/// Sau khi xoá thẻ thứ idx (trang đã dựng lại): chọn thẻ đứng vào chỗ đó (xoá thẻ cuối thì thẻ trước nó); hết thẻ thì ô đầu trang.
/// Không để focus nhảy lên nút đầu trang (vd «Xoá cả lịch sử») — lỡ bấm thêm Enter là thành việc khác.
pub fn focus_card_at(p: Rc<dyn Page>, idx: usize) {
    ui::after(50, move || {
        let cards: Vec<gtk::Widget> = keynav::targets(p.base().body.upcast_ref()).into_iter().filter(|w| w.is::<gtk::DrawingArea>()).collect();
        match cards.get(idx.min(cards.len().saturating_sub(1))) {
            Some(c) => keynav::focus_and_show(c),
            None => focus_first(p.as_ref()),
        }
    });
}

pub fn focus_first(p: &dyn Page) {
    if let Some(f) = p.first_target() {
        keynav::focus_and_show(&f);
    }
}
