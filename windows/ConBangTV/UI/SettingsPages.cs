using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using ConBangTV.Core;

namespace ConBangTV.UI;

/// Đổi trang phim: danh sách trang, đo nhanh, thêm / xoá, thêm lại trang mẫu.
public sealed class SitesPage : Page
{
    private readonly Dictionary<string, string> _checks = new();
    private readonly HashSet<string> _failedChecks = new();
    // Nhiều dòng: dán một lần nhiều trang, mỗi dòng một trang (Enter xuống dòng, Ctrl+Enter = «Thêm»)
    private readonly TextBox _add = new()
    {
        MinWidth = 420, MaxWidth = 560, MinHeight = 76, MaxHeight = 160, AcceptsReturn = true, TextWrapping = TextWrapping.NoWrap,
        VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
    };

    public SitesPage()
    {
        MenuKey = "sites";
        _add.PreviewKeyDown += (_, e) =>
        {
            if (e.Key != System.Windows.Input.Key.Enter || (System.Windows.Input.Keyboard.Modifiers & System.Windows.Input.ModifierKeys.Control) == 0)
                return;
            e.Handled = true;
            Add();
        };
    }

    protected override Task Load()
    {
        Build();
        return Task.CompletedTask;
    }

    private void Build()
    {
        Body.Children.Clear();
        Body.Children.Add(Ui.Header("Đổi trang phim"));
        Body.Children.Add(Ui.Dim("Trang đang dùng có màu xanh. Trang chậm / không vào được (nhà mạng chặn, đổi tên miền): bấm «Đo» rồi chọn trang khác.",
            14, new Thickness(0, 0, 0, 16)));
        var cur = Prefs.BaseUrl;
        var resting = Feed.RestingHosts();
        foreach (var s in Prefs.Sites)
        {
            var row = new WrapPanel { Margin = new Thickness(0, 0, 0, 2) };
            var host = Site.HostOf(s) ?? s;
            row.Children.Add(Ui.Pill((s == cur ? "●  " : "") + Site.DisplayName(host), () => Use(s), s == cur ? "active" : null, 260));
            row.Children.Add(Ui.Pill("Đo", () => _ = Check(s)));
            row.Children.Add(Ui.Pill("Xoá", async () =>
            {
                if (!await Main.Confirm($"Xoá {host} khỏi danh sách?", "", "Xoá")) return;
                if (!Prefs.RemoveSite(s)) Main.Toast("Phải còn ít nhất một trang.");
                Main.RebuildMenu();
                Build();
            }));
            if (resting.TryGetValue(host, out var until))
            {
                var untilText = DateTimeOffset.FromUnixTimeMilliseconds(until).ToLocalTime().ToString("HH:mm");
                var restLbl = Ui.Dim($"Đang nghỉ tới {untilText}", 14);
                restLbl.VerticalAlignment = VerticalAlignment.Center;
                restLbl.Margin = new Thickness(6, 0, 0, 10);
                row.Children.Add(restLbl);
            }
            if (_checks.TryGetValue(s, out var r))
            {
                var lbl = Ui.Dim(r, 14);
                lbl.VerticalAlignment = VerticalAlignment.Center;
                lbl.Margin = new Thickness(6, 0, 0, 10);
                row.Children.Add(lbl);
            }
            Body.Children.Add(row);
            if ((resting.ContainsKey(host) || _failedChecks.Contains(s)) && Site.TwinOf(s) is { } twinUrl)
            {
                var twinHost = Site.HostOf(twinUrl) ?? twinUrl;
                if (!resting.ContainsKey(twinHost))
                {
                    var sub = new WrapPanel { Margin = new Thickness(18, 0, 0, 6) };
                    sub.Children.Add(Ui.Pill($"→ Thử bản song sinh ({twinHost})", () =>
                    {
                        Prefs.BaseUrl = twinUrl;
                        Main.SetCategories(new());
                        Main.RebuildMenu();
                        Main.Toast($"Đã chuyển sang {twinHost}");
                        Build();
                    }));
                    Body.Children.Add(sub);
                }
            }
        }
        Body.Children.Add(Ui.Row(Ui.Pill("Đo tất cả", () => _ = CheckAll())));

        Body.Children.Add(Ui.Header("Thêm trang", new Thickness(0, 22, 0, 12)));
        Body.Children.Add(Ui.Dim(Prefs.AddSitesHint, 14, new Thickness(0, 0, 0, 6)));
        var add = new WrapPanel();
        _add.Margin = new Thickness(0, 0, 10, 10);
        // Ô nhập dùng lại qua các lần dựng: gỡ khỏi hàng cũ trước (không thì WPF báo «already the logical child»).
        (_add.Parent as Panel)?.Children.Remove(_add);
        add.Children.Add(_add);
        var addBtn = Ui.Pill("Thêm", Add);
        addBtn.VerticalAlignment = VerticalAlignment.Top;
        add.Children.Add(addBtn);
        Body.Children.Add(add);
        Body.Children.Add(Ui.Dim("Ctrl+Enter = Thêm. App đọc được trang kiểu yanhh3d, theme HaLim (hoathinh3d…), kiểu PhimMoi " +
                                 "(phimmois.fun), mephim.ddns.net, KKPhim (kkphim.com), NguonC (phim.nguonc.com), VSMOV (vsmov.com) và " +
                                 "CLB Phim Xưa (sc.k-20.xyz).", 14, new Thickness(0, 0, 0, 10)));
        var missing = Prefs.MissingPresets;
        if (missing.Count > 0)
        {
            Body.Children.Add(Ui.Dim("Thêm lại trang mẫu:", 14, new Thickness(0, 8, 0, 8)));
            var row = new WrapPanel();
            foreach (var m in missing)
                row.Children.Add(Ui.Pill("+ " + Site.HostOf(m), () =>
                {
                    Prefs.AddSite(m);
                    Build();
                }));
            Body.Children.Add(row);
        }
    }

    private void Use(string s)
    {
        if (s == Prefs.BaseUrl)
        {
            Main.ShowRoot(new HomePage());
            return;
        }
        Prefs.BaseUrl = s;
        Main.SetCategories(new());
        Main.ShowRoot(new HomePage());
        Main.Toast($"Đã đổi sang {Site.HostOf(s)}.");
    }

    /// «Thêm»: một trang mới → như trước (thêm, đo nhanh); nhiều trang → chỉ thêm cả loạt (không đổi trang đang dùng) và báo
    /// «Đã thêm N trang: …». Không có trang mới → báo, giữ chữ trong ô để sửa.
    private void Add()
    {
        var r = Prefs.AddSites(_add.Text);
        if (r.Added.Count == 0)
        {
            Main.Toast(r.NoneText());
            return;
        }
        _add.Text = "";
        if (r.Added.Count > 1 || r.Existing > 0 || r.Invalid > 0) Main.Toast(r.AddedText());
        Build();
        foreach (var u in r.Added) _ = Check(u);
    }

    private async Task Check(string s)
    {
        _checks[s] = "đang đo…";
        Build();
        try
        {
            var r = await Util.WithTimeout(25, () => Site.Check(s));
            _failedChecks.Remove(s);
            var key = s;
            if (r.MovedTo is { } moved && Prefs.NormalizeUrl(moved) is { } m && m != s)
            {
                if (r.Films > 0)
                {
                    Prefs.ReplaceSite(s, m);
                    Main.RebuildMenu();
                    Main.Toast($"Trang đã chuyển sang {Site.HostOf(m)} — app đã đổi theo.");
                    _checks.Remove(s);
                    key = m;
                }
                else
                {
                    _ = ConfirmReplaceMoved(s, m, Site.HostOf(s) ?? s, Site.HostOf(m) ?? m);
                }
            }
            _checks[key] = r.Films > 0 ? $"{r.Ms} ms · {r.Films} phim" : $"{r.Ms} ms · không thấy phim (bị chặn / đổi giao diện?)";
        }
        catch (Exception e)
        {
            _failedChecks.Add(s);
            _checks[s] = "lỗi: " + Util.Friendly(e);
        }
        var focusedText = (System.Windows.Input.Keyboard.FocusedElement as Button)?.Content as string;
        Build();
        if (focusedText != null) Refocus(focusedText);
    }

    private async Task ConfirmReplaceMoved(string oldUrl, string newUrl, string oldHost, string newHost)
    {
        if (await Main.Confirm($"Đổi {oldHost} sang {newHost}?",
            "Trang đích không đọc được phim nào (có thể là trang cảnh báo/chặn).",
            "Đổi sang tên miền mới", "Giữ nguyên"))
        {
            Prefs.ReplaceSite(oldUrl, newUrl);
            Main.RebuildMenu();
            Main.Toast($"Đã đổi sang {newHost}.");
            Build();
        }
    }

    private void Refocus(string text)
    {
        Dispatcher.BeginInvoke(() =>
        {
            var b = KeyNav.Targets(Body).OfType<Button>().FirstOrDefault(x => x.Content as string == text);
            b?.Focus();
        }, DispatcherPriority.Loaded);
    }

    private async Task CheckAll() => await Task.WhenAll(Prefs.Sites.Select(Check));
}

/// Cài đặt: tua, tự chuyển tập, cỡ giao diện, toàn màn hình, cập nhật, xoá lịch sử, phím tắt.
public sealed class SettingsPage : Page
{
    public SettingsPage()
    {
        MenuKey = "settings";
    }

    protected override Task Load()
    {
        Build();
        return Task.CompletedTask;
    }

    private void Option(string label, IEnumerable<(string Text, bool Active, Action Act)> choices, string? note = null)
    {
        Body.Children.Add(Ui.Text(label, 16, weight: FontWeights.SemiBold, margin: new Thickness(0, 14, 0, 8)));
        var row = new WrapPanel();
        foreach (var c in choices)
        {
            var act = c.Act;
            row.Children.Add(Ui.Pill(c.Text, () =>
            {
                var text = c.Text;
                act();
                Build();
                Dispatcher.BeginInvoke(() =>
                    KeyNav.Targets(Body).OfType<Button>().FirstOrDefault(x => x.Content as string == text)?.Focus(), DispatcherPriority.Loaded);
            }, c.Active ? "active" : null, 90));
        }
        Body.Children.Add(row);
        if (note != null) Body.Children.Add(Ui.Dim(note, 13.5, new Thickness(0, 0, 0, 4)));
    }

    private static void SetUnblock(int level)
    {
        Prefs.UnblockLevel = level;
        Net.SettingsChanged();
    }

    private static void SetSecureDns(bool on)
    {
        Prefs.SecureDns = on;
        Net.SettingsChanged();
    }

    private void Build()
    {
        Body.Children.Clear();
        Body.Children.Add(Ui.Header("Cài đặt"));
        Body.Children.Add(Ui.Row(
            Ui.Pill($"🌐  Trang phim: {Site.DisplayName(Site.HostOf(Prefs.BaseUrl) ?? Prefs.BaseUrl)}", () => Main.ShowRoot(new SitesPage())),
            Ui.Pill($"👤  Người xem: {Prefs.CurrentProfile.Name} — quản lý / giới hạn giờ xem…", () => Main.Push(new ProfilesPage()))));

        // Trang chủ (riêng từng người xem): tổng hợp mọi nguồn / theo trang đang dùng; hồ sơ trẻ em (tắt cần mã PIN phụ huynh)
        var who = Prefs.Profiles.Count >= 2 ? $" của {Prefs.CurrentProfile.Name}" : "";
        Option($"Trang chủ{who}", Prefs.Kids
            ? new[] { ("Tổng hợp (hồ sơ trẻ em)", true, (Action)(() => { })) }
            : new[]
            {
                ("Tổng hợp mọi nguồn", Prefs.HomeMix, (Action)(() => Prefs.HomeMix = true)),
                ("Theo trang đang dùng", !Prefs.HomeMix, () => Prefs.HomeMix = false),
            },
            "Tổng hợp: trang chủ lấy phim mới từ mọi trang trong danh sách (KKPhim, NguonC, VSMOV, CLB Phim Xưa và trang đang dùng), gộp " +
            "phim trùng giữa các trang («3 nguồn» — trang phim có nút đổi nguồn), xếp hàng theo lịch sử xem của từng người: phim đang xem " +
            "dở có tập mới ở bất kỳ trang nào, phim giống phim vừa xem, thể loại hay xem. Trang nào lỗi / quá 6 giây thì dùng bản lưu; lỗi " +
            "3 lần liên tiếp thì tạm nghỉ 30 phút.");
        Body.Children.Add(Ui.Text($"Hồ sơ trẻ em{who}", 16, weight: FontWeights.SemiBold, margin: new Thickness(0, 14, 0, 8)));
        var kidsRow = new WrapPanel();
        kidsRow.Children.Add(Ui.Pill("Bật", () =>
        {
            Prefs.Kids = true;
            Build();
        }, Prefs.Kids ? "active" : null, 90));
        kidsRow.Children.Add(Ui.Pill("Tắt", async () =>
        {
            if (!Prefs.Kids) return;
            // Trẻ không tự tắt được: phải nhập mã PIN phụ huynh (nếu đã đặt)
            if (Prefs.HasParentPin && !await Main.CheckParent("Nhập mã PIN phụ huynh để tắt hồ sơ trẻ em.")) return;
            Prefs.Kids = false;
            Build();
        }, !Prefs.Kids ? "active" : null, 90));
        Body.Children.Add(kidsRow);
        Body.Children.Add(Ui.Dim("Trang chủ chỉ có phim hoạt hình hợp trẻ em — thiếu nhi, gia đình, lồng tiếng; bỏ phim kinh dị / hình sự / " +
                                 "chiến tranh / 18+. Chỉ lọc trang chủ (tìm kiếm, mục của trang vẫn như cũ).", 13.5, new Thickness(0, 0, 0, 4)));
        // Các hàng trên trang chủ (riêng từng người xem): bật / tắt, đổi thứ tự, tự thêm. Hồ sơ trẻ em: cần mã PIN phụ huynh
        var rows = Ui.Pill($"☰  Các hàng trên trang chủ{who}…", async () =>
        {
            if (Prefs.Kids && Prefs.HasParentPin && !await Main.CheckParent("Nhập mã PIN phụ huynh để sửa các hàng trang chủ.")) return;
            Main.Push(new HomeRowsPage());
        });
        // Nguồn cho trang chủ tổng hợp (riêng từng người xem): bật / tắt KKPhim, NguonC, VSMOV, CLB Phim Xưa, trang web
        var ids = HomeFeed.AllSources().Ids;
        var onCount = ids.Count(x => !Prefs.HomeSrcOff.Contains(x));
        var sources = Ui.Pill($"Nguồn cho trang chủ: {(onCount > 0 ? onCount : ids.Count)} / {ids.Count}…", async () =>
        {
            if (Prefs.Kids && Prefs.HasParentPin && !await Main.CheckParent("Nhập mã PIN phụ huynh để sửa trang chủ.")) return;
            Main.Push(new HomeSourcesPage());
        });
        var homeRow = Ui.Row(rows, sources);
        homeRow.Margin = new Thickness(0, 10, 0, 4);
        Body.Children.Add(homeRow);
        Body.Children.Add(Ui.Dim("Trên trang chủ: nhấn phải (hoặc phím Menu / M) trên một phim của hàng để ẩn / chuyển nhanh hàng đó.", 13.5,
            new Thickness(0, 0, 0, 4)));
        var resting = Feed.RestingHosts();
        if (resting.Count > 0)
        {
            var until = DateTimeOffset.FromUnixTimeMilliseconds(resting.Values.Max()).ToLocalTime().ToString("HH:mm");
            var names = string.Join(", ", resting.Keys.Select(h => Site.Tag(h, Prefs.Sites)));
            Body.Children.Add(Ui.Pill($"↻  Thử lại ngay: {names} (đang tạm nghỉ tới {until})", () =>
            {
                Feed.ClearRest();
                Main.Toast("Trang chủ sẽ hỏi lại các trang này ở lần tải tới.");
                Build();
            }));
        }

        Option("Mỗi lần bấm ◀ ▶ khi xem phim tua", new[] { 5, 10, 15, 30 }.Select(s =>
            ($"{s} giây", Prefs.SeekStep == s, (Action)(() => Prefs.SeekStep = s))), "Giữ phím thì tua nhanh dần.");
        Option("Hết tập tự chuyển sang tập sau", new[]
        {
            ("Bật", Prefs.AutoNext, (Action)(() => Prefs.AutoNext = true)),
            ("Tắt", !Prefs.AutoNext, () => Prefs.AutoNext = false),
        });
        Option("Trình phát (thử nghiệm)", new[]
        {
            ("Native (mpv)", Prefs.NativePlayer, (Action)(() => Prefs.NativePlayer = true)),
            ("Web (WebView2)", !Prefs.NativePlayer, () => Prefs.NativePlayer = false),
        }, Player.NativeVideo.Available
            ? "Native: luồng phim trực tiếp (KKPhim, VSMOV, CLB Phim Xưa…) phát bằng mpv thay cho trang web — nhẹ hơn, giải mã bằng card đồ hoạ. " +
              "Trình phát nhúng có mã hoá riêng (yanhh3d, NguonC…) vẫn phát bằng trang; luồng nào mpv không mở được thì app tự chuyển sang trình phát web."
            : "Bản này thiếu libmpv — đang phát bằng trình phát web.");
        Option("Server dự phòng KKPhim", new[]
        {
            ("Bật", Prefs.KkBackup, (Action)(() => Prefs.KkBackup = true)),
            ("Tắt", !Prefs.KkBackup, () => Prefs.KkBackup = false),
        }, "Với yanhh3d, hoathinh3d, hhkungfu… (trình phát của trang hay hỏng cùng lúc) app tìm cùng phim, cùng tập trên KKPhim " +
           "và thêm server «KKPhim Vietsub / Thuyết Minh» vào bảng ▼ lúc xem; trang không vào được mà KKPhim có tập đó thì vẫn xem được.");
        Option("Server dự phòng NguonC", new[]
        {
            ("Bật", Prefs.NcBackup, (Action)(() => Prefs.NcBackup = true)),
            ("Tắt", !Prefs.NcBackup, () => Prefs.NcBackup = false),
        }, "Như KKPhim nhưng tìm trên NguonC (hay có tập mới sớm) và thêm server «NguonC Vietsub…». Trình phát của NguonC chạy " +
           "quảng cáo trước phim — app tự bỏ qua.");
        Option("Cỡ giao diện", new[] { 1.0, 1.25, 1.5, 1.75 }.Select(s =>
            ($"{s * 100:0}%", Math.Abs(Prefs.UiScale - s) < 0.01, (Action)(() =>
            {
                Prefs.UiScale = s;
                Main.ApplyScale();
            }))), "Máy cắm tivi, ngồi xa: chọn 150% hoặc 175%.");
        Option("Mở app ở chế độ toàn màn hình", new[]
        {
            ("Bật", Prefs.StartFullscreen, (Action)(() =>
            {
                Prefs.StartFullscreen = true;
                Main.SetFullscreen(true);
            })),
            ("Tắt", !Prefs.StartFullscreen, () =>
            {
                Prefs.StartFullscreen = false;
                Main.SetFullscreen(false);
            }),
        }, "F11 (hoặc Alt+Enter) để bật / tắt toàn màn hình bất cứ lúc nào; đang toàn màn hình thì menu có mục «Thoát toàn màn hình», " +
           "Esc ở menu cũng thoát.");
        Option("Thu nhỏ cửa sổ app lúc đang xem phim", new[]
        {
            ("Phim chạy tiếp ở cửa sổ nhỏ", Prefs.MiniOnMinimize, (Action)(() => Prefs.MiniOnMinimize = true)),
            ("Dừng theo app", !Prefs.MiniOnMinimize, () => Prefs.MiniOnMinimize = false),
        }, "Lúc xem: nút «▣ Thu nhỏ» (phím W) đưa phim ra cửa sổ nhỏ góc màn hình; bấm đúp thanh dưới cửa sổ nhỏ để phóng to.");
        Option("DNS mã hoá (DoH / DoT)", new[]
        {
            ("Bật", Prefs.SecureDns, (Action)(() => SetSecureDns(true))),
            ("Tắt", !Prefs.SecureDns, () => SetSecureDns(false)),
        }, $"Hỏi địa chỉ trang qua DNS mã hoá thay cho DNS nhà mạng: DoH rồi DoT, lần lượt {Doh.Providers}; lỗi hết thì dùng DNS " +
           "của máy — app không hỏng khi DNS mã hoá bị chặn. Nhà mạng không đọc / sửa được truy vấn DNS (vẫn thấy tên trang lúc kết " +
           "nối — Vượt chặn lo phần này).");
        Option("Vượt chặn nhà mạng", new[]
        {
            ("Tắt", Prefs.UnblockLevel == 0, (Action)(() => SetUnblock(0))),
            ("Mức 1", Prefs.UnblockLevel == 1, () => SetUnblock(1)),
            ("Mức 2", Prefs.UnblockLevel == 2, () => SetUnblock(2)),
        }, "Trang không vào được / quá thời gian chờ (nhà mạng chặn theo tên trang, vd phimmois.fun): bật Mức 1 — app chia nhỏ " +
           "gói bắt tay HTTPS (cả yêu cầu HTTP thường). Ở Mức 1 mà trang vẫn không trả lời thì app tự thử Mức 2 cho riêng trang đó và " +
           "nhớ 7 ngày. Trang / ảnh bìa bị chặn bằng DNS (trả 0.0.0.0, 127.0.0.1 hay địa chỉ trang cảnh báo) thì app tự hỏi lại địa " +
           "chỉ qua DNS mã hoá. Không cần VPN.");
        Body.Children.Add(Ui.Row(Ui.Pill(Prefs.ShadowsocksConfig() is { } sc ? $"Proxy Shadowsocks: {sc.Host}:{sc.Port}"
            : Prefs.ProxyConfig() is { } pc ? $"Proxy SOCKS5: {pc.Host}:{pc.Port}" : "Proxy: tắt",
            () => Main.Push(new ProxyPage()))));
        Option("Tự kiểm tra bản mới", new[]
        {
            ("Bật", Prefs.AutoUpdate, (Action)(() => Prefs.AutoUpdate = true)),
            ("Tắt", !Prefs.AutoUpdate, () => Prefs.AutoUpdate = false),
        });
        Body.Children.Add(Ui.Row(
            Ui.Pill("Kiểm tra cập nhật", () => _ = Main.CheckUpdate(true)),
            Ui.Pill("Xoá lịch sử xem", async () =>
            {
                if (!await Main.Confirm("Xoá cả lịch sử xem?", "Xoá danh sách Xem tiếp và chỗ đang xem của mọi tập.", "Xoá hết")) return;
                Prefs.ClearHistory();
                Main.Toast("Đã xoá lịch sử xem.");
            }),
            Ui.Pill("Xoá dữ liệu duyệt web", async () =>
            {
                if (!await Main.Confirm("Xoá dữ liệu duyệt web?", "Xoá cookie, bộ nhớ đệm của các trang phim và ảnh bìa đã lưu.", "Xoá")) return;
                await Player.PlayerView.ClearBrowsingData();
                Main.Toast("Đã xoá dữ liệu duyệt web.");
            })));

        Body.Children.Add(Ui.Header("Phím tắt", new Thickness(0, 26, 0, 10)));
        Body.Children.Add(Ui.Dim(
            "Mũi tên: di chuyển  •  Enter: chọn  •  Esc / Backspace / Back của remote: quay lại  •  F11: toàn màn hình  •  Ctrl+F: tìm kiếm\n" +
            "Khi xem phim: Space / Enter / K: phát / dừng  •  ◀ ▶ (J / L): tua  •  ▲: thời gian  •  ▼ / M: menu (server, tập, tốc độ…)  •  " +
            "N / P (PageDown / PageUp): tập sau / trước  •  0–9: nhảy tới 0–90%  •  F: toàn màn hình  •  W: thu nhỏ phim  •  Esc: thoát phim\n" +
            "Chuột: rê để hiện thanh điều khiển, bấm vào phim để phát / dừng, bấm đúp để toàn màn hình.", 14.5));

        Body.Children.Add(Ui.Header("Giới thiệu", new Thickness(0, 26, 0, 10)));
        Body.Children.Add(Ui.Dim($"MTV cho Windows — bản {UpdateCheck.CurrentVersion}", 15));
        // Mã Downloader để cài bản TV lên tivi của mình / của người quen (InvitePage)
        Body.Children.Add(Ui.Row(
            Ui.Pill($"Cài lên tivi / mời bạn bè — mã Downloader {Invite.Code}", () => Main.Push(new InvitePage()))));
        Body.Children.Add(Ui.Row(
            Ui.Pill("Báo lỗi / góp ý: github.com/maptoan/MTV/issues", () => Ui.OpenBrowser("https://github.com/maptoan/MTV/issues")),
            Ui.Pill("Miễn trừ trách nhiệm & quyền riêng tư", () => _ = Main.ShowDisclaimer(false)),
            Ui.Pill("Trang phát hành", () => Ui.OpenBrowser(UpdateCheck.ReleasesPage))));
        Body.Children.Add(Ui.Dim($"Dữ liệu của app: {Prefs.DataDir}", 13, new Thickness(0, 6, 0, 0)));
    }
}
