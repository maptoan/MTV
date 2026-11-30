package vn.mtv.tv

import android.content.res.Configuration
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

class SettingsActivity : BaseActivity() {
    companion object {
        const val CONTACT_URL = "https://github.com/maptoan/MTV/issues"

        /** "profiles": mở Cài đặt ở mục Người xem (nút "Sửa người xem…" của màn "Ai đang xem?"). */
        const val EXTRA_SECTION = "section"

        /**
         * true: chỉ phần Người xem — mở từ màn "Ai đang xem?" đang chặn cửa mà người đang dùng có mã PIN: các mục còn lại là của
         * người đó (xoá lịch sử, Xem riêng, hồ sơ trẻ em, trang phim…), chưa nhập mã PIN thì không được đụng.
         */
        const val EXTRA_PROFILES_ONLY = "profiles_only"
    }

    private lateinit var url: EditText
    private lateinit var result: TextView
    private lateinit var recent: LinearLayout
    private lateinit var profileRow: LinearLayout
    private lateinit var serverBtn: TextView
    private var testToken = 0

    private lateinit var proxyHost: EditText
    private lateinit var proxyPort: EditText
    private lateinit var proxyUser: EditText
    private lateinit var proxyPass: EditText
    private lateinit var proxyBtn: TextView
    private lateinit var proxyKindBtn: TextView
    private lateinit var proxyDnsBtn: TextView
    private lateinit var proxyScopeBtn: TextView
    private lateinit var proxyResult: TextView
    private var proxyToken = 0

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        applyLayout() // điện thoại xoay ngang / dọc
    }

    /** Điện thoại cầm dọc: lề nhỏ, các ô proxy xếp dọc (hàng nút tự xuống dòng — FlowRow). */
    private fun applyLayout() {
        val narrow = Screen.narrow(this)
        findViewById<View>(R.id.settingsBody).padH(dp(if (narrow) 16 else 48))
        for (id in intArrayOf(R.id.proxyRow1, R.id.proxyRow2)) {
            val row = findViewById<LinearLayout>(id)
            row.orientation = if (narrow) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
            for (k in 0 until row.childCount) {
                val lp = row.getChildAt(k).layoutParams as LinearLayout.LayoutParams
                if (k > 0) {
                    lp.marginStart = if (narrow) 0 else dp(12)
                    lp.leftMargin = lp.marginStart // app không bật RTL: trái = đầu (marginStart đã giải ra lúc dựng)
                    lp.topMargin = if (narrow) dp(8) else 0
                }
                lp.width = if (narrow) LinearLayout.LayoutParams.MATCH_PARENT else 0
                // Ô máy chủ rộng gấp 3 ô cổng (hàng đầu); hàng tên / mật khẩu chia đôi
                lp.weight = if (narrow) 0f else if (id == R.id.proxyRow1 && k == 0) 3f else 1f
            }
            row.requestLayout()
        }
        // Nút chữ dài (vd «Server ưu tiên (…): …»): màn hẹp cho xuống 2 dòng thay vì cắt «…»
        fun walk(v: View) {
            if (v is TextView && v !is EditText && v.isClickable && v.isFocusable) {
                if (narrow) {
                    v.setSingleLine(false)
                    v.maxLines = 2
                } else {
                    v.setSingleLine(true)
                }
            }
            if (v is ViewGroup) for (i in 0 until v.childCount) walk(v.getChildAt(i))
        }
        walk(findViewById(R.id.settingsBody))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)
        applyLayout()
        url = findViewById(R.id.url)
        result = findViewById(R.id.testResult)
        recent = findViewById(R.id.recent)
        profileRow = findViewById(R.id.profileRow)
        setupProfiles()

        url.setText(Prefs.baseUrl)
        url.leaveWithUpDown()
        url.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_DONE) {
                findViewById<View>(R.id.btnSave).requestFocus()
            }
            false
        }
        findViewById<View>(R.id.btnSave).setOnClickListener { save() }
        findViewById<View>(R.id.btnTest).setOnClickListener { test() }
        findViewById<View>(R.id.btnDefault).setOnClickListener {
            url.setText(Prefs.DEFAULT_BASE)
            save()
        }
        findViewById<View>(R.id.btnRemove).setOnClickListener { removeCurrent() }

        val seek = findViewById<TextView>(R.id.btnSeek)
        val steps = listOf(5, 10, 15, 30, 60)
        fun showSeek() {
            seek.text = "Bước tua ◀ ▶: ${Prefs.seekStep} giây"
        }
        showSeek()
        seek.setOnClickListener {
            Prefs.seekStep = steps[(steps.indexOf(Prefs.seekStep) + 1) % steps.size]
            showSeek()
        }

        val autoNext = findViewById<TextView>(R.id.btnAutoNext)
        fun showAutoNext() {
            autoNext.text = "Tự chuyển tập khi hết: ${if (Prefs.autoNext) "Bật" else "Tắt"}"
        }
        showAutoNext()
        autoNext.setOnClickListener {
            Prefs.autoNext = !Prefs.autoNext
            showAutoNext()
        }

        serverBtn = findViewById(R.id.btnServer)
        showServer()
        serverBtn.setOnClickListener {
            Prefs.setServer(Site.hostOf(Prefs.baseUrl), null, null)
            showServer()
            toast("Đã đặt lại. App sẽ nhớ server được chọn lần tới trong lúc xem.")
        }

        val kk = findViewById<TextView>(R.id.btnKkBackup)
        fun showKk() {
            kk.text = "Server dự phòng KKPhim: ${if (Prefs.kkBackup) "Bật" else "Tắt"}"
        }
        showKk()
        kk.setOnClickListener {
            Prefs.kkBackup = !Prefs.kkBackup
            showKk()
        }
        val nc = findViewById<TextView>(R.id.btnNcBackup)
        fun showNc() {
            nc.text = "Server dự phòng NguonC: ${if (Prefs.ncBackup) "Bật" else "Tắt"}"
        }
        showNc()
        nc.setOnClickListener {
            Prefs.ncBackup = !Prefs.ncBackup
            showNc()
        }

        // Thu nhỏ phim: hình trong hình của Android (TV có tính năng này) hoặc cửa sổ nhỏ trong app
        val pipHelp = findViewById<TextView>(R.id.pipHelp)
        pipHelp.visibility = View.VISIBLE
        if (PlayerActivity.pipSupported(this)) {
            // Bấm Home khi đang xem: thu nhỏ phim vào góc (chỉ TV / máy có hình trong hình)
            val pipBtn = findViewById<TextView>(R.id.btnPipHome)
            fun showPip() {
                pipBtn.text = "Bấm Home khi đang xem: ${if (Prefs.pipOnHome) "thu nhỏ phim vào góc" else "dừng phim"}"
            }
            showPip()
            pipBtn.visibility = View.VISIBLE
            pipBtn.setOnClickListener {
                Prefs.pipOnHome = !Prefs.pipOnHome
                showPip()
            }
        } else {
            pipHelp.text = "Thu nhỏ phim: lúc xem nhấn ▼ → «Thu nhỏ vào góc» — phim chạy tiếp ở góc màn hình trong lúc chọn " +
                "phim khác trong app. TV này không có hình trong hình của Android nên phim không nổi lên app khác được; rời " +
                "app thì phim dừng. Đầu menu bên trái có «Phóng to» và «Tắt phim thu nhỏ»."
        }

        // Nhà nhiều người xem: các nút của riêng người đang dùng ghi rõ tên
        val who = if (Prefs.profiles.size >= 2) Prefs.profile.name else null

        // Trang chủ: tổng hợp mọi nguồn / theo trang đang dùng (riêng từng người xem); nguồn đang tạm nghỉ → thử lại ngay
        val homeBtn = findViewById<TextView>(R.id.btnHomeMix)
        val kidsBtn = findViewById<TextView>(R.id.btnKids)
        fun showHomeMix() {
            homeBtn.text = "Trang chủ${who?.let { " của $it" } ?: ""}: " + when {
                Prefs.kids -> "Tổng hợp (hồ sơ trẻ em)"
                Prefs.homeMix -> "Tổng hợp mọi nguồn"
                else -> "Theo trang đang dùng"
            }
            kidsBtn.text = "Hồ sơ trẻ em${who?.let { " ($it)" } ?: ""}: ${if (Prefs.kids) "Bật" else "Tắt"}"
        }
        showHomeMix()
        homeBtn.setOnClickListener {
            if (Prefs.kids) {
                toast("Hồ sơ trẻ em luôn dùng trang chủ tổng hợp (chỉ phim hoạt hình hợp trẻ em).")
                return@setOnClickListener
            }
            Prefs.homeMix = !Prefs.homeMix
            showHomeMix()
        }
        // Bật thì không cần mã; tắt phải nhập mã PIN phụ huynh (nếu đã đặt) — trẻ không tự tắt được
        kidsBtn.setOnClickListener {
            if (!Prefs.kids) {
                Prefs.kids = true
                showHomeMix()
                toast("Đã bật hồ sơ trẻ em: trang chủ chỉ có phim hoạt hình hợp trẻ em.")
            } else {
                ProfileUi.parentUnlock(this, "Mã PIN phụ huynh để tắt hồ sơ trẻ em") {
                    Prefs.kids = false
                    showHomeMix()
                }
            }
        }
        // Các hàng trên trang chủ (riêng từng người xem): bật / tắt, đổi thứ tự. Hồ sơ trẻ em: cần mã PIN phụ huynh
        findViewById<TextView>(R.id.btnHomeRows).apply {
            text = "Các hàng trên trang chủ${who?.let { " ($it)" } ?: ""}…"
            setOnClickListener {
                if (Prefs.kids) {
                    ProfileUi.parentUnlock(this@SettingsActivity, "Mã PIN phụ huynh để sửa các hàng trang chủ") {
                        HomeRowsUi.show(this@SettingsActivity)
                    }
                } else {
                    HomeRowsUi.show(this@SettingsActivity)
                }
            }
        }
        // Nguồn cho trang chủ tổng hợp (riêng từng người xem): bật / tắt KKPhim, NguonC, VSMOV, CLB Phim Xưa, trang web
        findViewById<TextView>(R.id.btnHomeSources).apply {
            fun label() {
                val ids = HomeFeed.allSources().ids
                val on = ids.count { it !in Prefs.homeSrcOff }.takeIf { it > 0 } ?: ids.size
                text = "Nguồn cho trang chủ: $on / ${ids.size}…"
            }
            label()
            setOnClickListener {
                val open = { HomeRowsUi.sources(this@SettingsActivity) { label() } }
                if (Prefs.kids) ProfileUi.parentUnlock(this@SettingsActivity, "Mã PIN phụ huynh để sửa trang chủ") { open() } else open()
            }
        }
        val retryBtn = findViewById<TextView>(R.id.btnFeedRetry)
        val resting = Feed.restingHosts()
        if (resting.isNotEmpty()) {
            val sites = Prefs.sites
            val until = java.text.SimpleDateFormat("HH:mm", java.util.Locale.US).format(java.util.Date(resting.values.maxOrNull() ?: 0L))
            retryBtn.visibility = View.VISIBLE
            retryBtn.text = "Thử lại ngay: " + resting.keys.joinToString(", ") { siteTag(it, sites) } + " (đang tạm nghỉ tới $until)"
            retryBtn.setOnClickListener {
                Feed.clearRest()
                showSites()
                retryBtn.visibility = View.GONE
                toast("Trang chủ sẽ hỏi lại các trang này ở lần tải tới.")
            }
        }
        findViewById<TextView>(R.id.btnClearHistory).apply {
            text = if (who != null) "Xoá lịch sử xem của $who" else "Xoá lịch sử xem"
            setOnClickListener {
                Prefs.clearHistory()
                toast(if (who != null) "Đã xoá lịch sử xem của $who." else "Đã xoá lịch sử xem.")
            }
        }
        findViewById<View>(R.id.btnClearCache).setOnClickListener {
            ImageLoader.clearDisk()
            BrowsingData.clear(this) { toast("Đã xoá ảnh, cookie và dữ liệu duyệt web.") }
        }
        val dohBtn = findViewById<TextView>(R.id.btnDoh)
        fun showDoh() {
            dohBtn.text = "DNS mã hoá: ${if (Prefs.secureDns) "Bật (DoH / DoT: ${Doh.providers})" else "Tắt"}"
        }
        showDoh()
        dohBtn.setOnClickListener {
            Prefs.secureDns = !Prefs.secureDns
            AppProxy.apply()
            showDoh()
        }
        val unblockBtn = findViewById<TextView>(R.id.btnUnblock)
        fun showUnblock() {
            unblockBtn.text = "Vượt chặn nhà mạng: ${if (!Prefs.unblock) "Tắt" else if (Prefs.unblockLevel >= 2) "Mức 2 (đảo thứ tự)" else "Mức 1 (chia nhỏ)"}" +
                if (Prefs.unblock && !AppProxy.webViewSupported) " (WebView quá cũ: chỉ phần đọc trang)" else ""
        }
        showUnblock()
        unblockBtn.setOnClickListener {
            // Tắt → Mức 1 → Mức 2 → Tắt
            when {
                !Prefs.unblock -> { Prefs.unblock = true; Prefs.unblockLevel = 1 }
                Prefs.unblockLevel < 2 -> Prefs.unblockLevel = 2
                else -> Prefs.unblock = false
            }
            AppProxy.apply()
            showUnblock()
        }
        val privateBtn = findViewById<TextView>(R.id.btnPrivate)
        fun showPrivate() {
            privateBtn.text = "Xem riêng${who?.let { " của $it" } ?: ""} (không lưu lịch sử): ${if (Prefs.privateMode) "Bật" else "Tắt"}"
        }
        showPrivate()
        privateBtn.setOnClickListener {
            Prefs.privateMode = !Prefs.privateMode
            showPrivate()
        }
        val autoClearBtn = findViewById<TextView>(R.id.btnAutoClear)
        fun showAutoClear() {
            autoClearBtn.text = "Tự xoá dữ liệu web khi rời app: ${if (Prefs.autoClearWeb) "Bật" else "Tắt"}"
        }
        showAutoClear()
        autoClearBtn.setOnClickListener {
            Prefs.autoClearWeb = !Prefs.autoClearWeb
            showAutoClear()
        }

        val updateResult = findViewById<TextView>(R.id.updateResult)
        findViewById<TextView>(R.id.btnUpdateCheck).apply {
            text = "Kiểm tra cập nhật (đang dùng ${BuildConfig.VERSION_NAME})"
            setOnClickListener { Updater.checkNow(this@SettingsActivity) { updateResult.text = it } }
        }
        val autoUpdate = findViewById<TextView>(R.id.btnAutoUpdate)
        fun showAutoUpdate() {
            autoUpdate.text = "Tự động cập nhật: ${if (Prefs.autoUpdate) "Bật" else "Tắt"}"
        }
        showAutoUpdate()
        autoUpdate.setOnClickListener {
            Prefs.autoUpdate = !Prefs.autoUpdate
            showAutoUpdate()
        }

        // Mở trang Telegram ngay trong app (TV thường không có Telegram / trình duyệt riêng)
        findViewById<TextView>(R.id.btnInvite).apply {
            text = "${Invite.TITLE} — mã Downloader ${Invite.CODE}"
            setOnClickListener { InviteActivity.open(this@SettingsActivity) }
        }
        findViewById<View>(R.id.btnContact).setOnClickListener { startActivity(WebActivity.intent(this, CONTACT_URL)) }
        findViewById<View>(R.id.btnDisclaimer).setOnClickListener { DisclaimerActivity.open(this, gate = false) }

        val version = packageManager.getPackageInfo(packageName, 0).versionName
        findViewById<TextView>(R.id.about).text =
            "${getString(R.string.app_name)} $version — xem phim từ trang web trên tivi bằng remote / bàn phím."
        showSites()
        setupProxy()
        if (intent.getBooleanExtra(EXTRA_PROFILES_ONLY, false)) profilesOnly()
        if (intent.getStringExtra(EXTRA_SECTION) == "profiles") {
            val i = Prefs.profiles.indexOfFirst { it.id == Prefs.profileId }.coerceAtLeast(0)
            profileRow.getChildAt(i)?.requestFocus()
        } else {
            url.requestFocus()
        }
    }

    /** Ẩn mọi phần sau mục Người xem (và nút Đồng bộ) — xem EXTRA_PROFILES_ONLY. */
    private fun profilesOnly() {
        val body = findViewById<LinearLayout>(R.id.settingsBody)
        (body.getChildAt(0) as? TextView)?.text = "Người xem"
        findViewById<View>(R.id.btnSync).visibility = View.GONE
        // Mục Người xem: nhãn, hàng người xem (trong HorizontalScrollView), hàng nút, dòng giải thích — ẩn từ sau dòng đó
        val end = body.indexOfChild(profileRow.parent as View) + 2
        for (i in end + 1 until body.childCount) body.getChildAt(i).visibility = View.GONE
    }

    // ---- Người xem (xem Prefs.Profile, ProfileUi) ----

    private fun setupProfiles() {
        showProfiles()
        findViewById<View>(R.id.btnProfileAdd).setOnClickListener {
            ProfileUi.add(this) { p ->
                toast("Đã thêm ${p.name}. Đổi người xem: mục «Người xem» đầu menu, hoặc chọn lúc mở app.")
                reopenAtProfiles()
            }
        }
        findViewById<View>(R.id.btnLimits).setOnClickListener { ProfileUi.limits(this) { reopenAtProfiles() } }
        findViewById<View>(R.id.btnSync).setOnClickListener { SyncUi.show(this) }
        val ask = findViewById<TextView>(R.id.btnAskProfile)
        fun showAsk() {
            ask.text = "Hỏi «Ai đang xem?» khi mở app: ${if (Prefs.askProfile) "Bật" else "Tắt"}"
        }
        showAsk()
        ask.setOnClickListener {
            Prefs.askProfile = !Prefs.askProfile
            showAsk()
        }
    }

    private fun showProfiles() {
        profileRow.removeAllViews()
        val inflater = LayoutInflater.from(this)
        for (p in Prefs.profiles) {
            val b = inflater.inflate(R.layout.item_button, profileRow, false) as TextView
            ProfileUi.showOn(b, p)
            b.isActivated = p.id == Prefs.profileId
            b.setOnClickListener { ProfileUi.manage(this, p) { reopenAtProfiles() } }
            profileRow.addView(b)
        }
    }

    /** Đổi người xem / sửa người xem: dựng lại cả màn (trang phim, server ưu tiên, Xem riêng… là của người đang dùng). */
    private fun reopenAtProfiles() {
        intent.putExtra(EXTRA_SECTION, "profiles")
        recreate()
    }

    // ---- Proxy SOCKS5 / Shadowsocks (xem AppProxy) ----

    private val ssKind get() = Prefs.proxyKind == "ss"

    private fun setupProxy() {
        proxyHost = findViewById(R.id.proxyHost)
        proxyPort = findViewById(R.id.proxyPort)
        proxyUser = findViewById(R.id.proxyUser)
        proxyPass = findViewById(R.id.proxyPass)
        proxyBtn = findViewById(R.id.btnProxy)
        proxyKindBtn = findViewById(R.id.btnProxyKind)
        proxyDnsBtn = findViewById(R.id.btnProxyDns)
        proxyScopeBtn = findViewById(R.id.btnProxyScope)
        proxyResult = findViewById(R.id.proxyResult)

        loadProxyFields()
        listOf(proxyHost, proxyPort, proxyUser, proxyPass).forEach { it.leaveWithUpDown() }

        proxyKindBtn.setOnClickListener {
            // Mỗi kiểu giữ máy chủ / khoá riêng: đổi kiểu thì hiện ô của kiểu kia (đang bật thì đổi luôn đường đi)
            Prefs.proxyKind = if (ssKind) "socks5" else "ss"
            loadProxyFields()
            AppProxy.apply()
            showProxy()
        }

        proxyBtn.setOnClickListener {
            // Bật thì lưu luôn máy chủ / cổng đang nhập (sai thì báo, không bật)
            if (!Prefs.proxyOn && !saveProxyFields()) return@setOnClickListener
            Prefs.proxyOn = !Prefs.proxyOn
            AppProxy.apply()
            showProxy()
        }
        proxyDnsBtn.setOnClickListener {
            Prefs.proxyRemoteDns = !Prefs.proxyRemoteDns
            AppProxy.apply()
            showProxy()
        }
        proxyScopeBtn.setOnClickListener {
            Prefs.proxySitesOnly = !Prefs.proxySitesOnly
            AppProxy.apply()
            showProxy()
        }
        findViewById<View>(R.id.btnProxySave).setOnClickListener {
            if (saveProxyFields()) {
                AppProxy.apply()
                showProxy()
                toast(if (Prefs.proxyOn) "Đã lưu proxy." else "Đã lưu proxy — nhấn «Proxy: Tắt» để bật.")
            }
        }
        findViewById<View>(R.id.btnProxyTest).setOnClickListener { testProxy() }
        showProxy()
    }

    /** Ô nhập theo kiểu đang chọn. Shadowsocks: ô "tên đăng nhập" = kiểu mã hoá, ô "mật khẩu" = khoá. */
    private fun loadProxyFields() {
        if (ssKind) {
            proxyHost.setText(Prefs.ssHost)
            proxyPort.setText(if (Prefs.ssPort in 1..65535) Prefs.ssPort.toString() else "")
            proxyUser.setText(Prefs.ssMethod)
            proxyPass.setText(Prefs.ssKey)
            proxyHost.hint = "Máy chủ Shadowsocks, hoặc dán link ss://… (3X-UI: nút QR / Copy của người dùng)"
            proxyPort.hint = "Cổng"
            proxyUser.hint = "Kiểu mã hoá (trống = ${SsMethod.DEFAULT.id})"
            proxyPass.hint = "Khoá (3X-UI: khoá-máy-chủ:khoá-người-dùng) / mật khẩu"
        } else {
            proxyHost.setText(Prefs.proxyHost)
            proxyPort.setText(if (Prefs.proxyHost.isEmpty()) "" else Prefs.proxyPort.toString())
            proxyUser.setText(Prefs.proxyUser)
            proxyPass.setText(Prefs.proxyPass)
            proxyHost.hint = "Máy chủ proxy (vd 103.1.2.3 hoặc dán socks5://user:pass@host:cổng)"
            proxyPort.hint = "Cổng (vd 1080)"
            proxyUser.hint = "Tên đăng nhập (bỏ trống nếu không có)"
            proxyPass.hint = "Mật khẩu (bỏ trống nếu không có)"
        }
    }

    private fun showProxy() {
        proxyBtn.text = "Proxy: ${if (Prefs.proxyOn) "Bật" else "Tắt"}"
        proxyKindBtn.text = "Kiểu: ${if (ssKind) "Shadowsocks" else "SOCKS5"}"
        proxyDnsBtn.text = "DNS: ${if (Prefs.proxyRemoteDns) "của proxy" else "của thiết bị"}"
        proxyScopeBtn.text = "Dùng cho: ${if (Prefs.proxySitesOnly) "chỉ trang phim" else "toàn bộ app"}"
        proxyResult.setTextColor(colorOf(R.color.text_dim))
        val c = Prefs.proxyConfig()
        val ss = Prefs.ssConfig()
        val old = if (AppProxy.webViewSupported) "" else "\n⚠ WebView của TV quá cũ, không đi qua proxy được: video và Duyệt web vẫn đi thẳng."
        proxyResult.text = (
            when {
                ss != null -> "Đang bật Shadowsocks: ${ss.host}:${ss.port} · ${ss.method}$old"
                c != null -> "Đang bật SOCKS5: ${c.host}:${c.port}" + (if (c.user.isNotEmpty()) " · có đăng nhập" else "") + old
                else -> "Đang tắt — app dùng mạng mặc định của TV."
            }
            ) + "\nDNS của proxy: proxy tự tìm địa chỉ trang (vượt chặn tên miền của nhà mạng); DNS của thiết bị: TV tự tìm " +
            "rồi chỉ gửi IP cho proxy. Chỉ trang phim: video, ảnh, cập nhật app đi thẳng mạng nhà (đỡ tốn proxy)." +
            "\nSOCKS5 không mã hoá: nhà mạng thấy tên trang, tên đăng nhập / mật khẩu proxy. Shadowsocks mã hoá cả đường tới máy " +
            "chủ (vd lối vào Shadowsocks của 3X-UI, TCP, kiểu 2022-blake3-aes-256-gcm): nhà mạng chỉ thấy dữ liệu ngẫu nhiên."
    }

    /** Đọc ô nhập theo kiểu (dán link ss:// / socks5:// thì tự đổi kiểu). Trả SocksConfig / SsConfig; sai thì báo, trả null. */
    private fun readProxyFields(): Any? {
        val text = proxyHost.text.toString().trim()
        when {
            text.startsWith("ss://", ignoreCase = true) -> {
                val c = try {
                    SsLink.parse(text, Prefs.proxyRemoteDns, Prefs.proxySitesOnly)
                } catch (e: IllegalArgumentException) {
                    toast(e.message ?: "Link ss:// không đọc được.")
                    return null
                }
                if (!ssKind) Prefs.proxyKind = "ss"
                showSsFields(c)
                showProxy()
                return c
            }
            text.startsWith("socks", ignoreCase = true) && "://" in text && ssKind -> {
                Prefs.proxyKind = "socks5"
                val (u, p) = proxyUser.text.toString() to proxyPass.text.toString()
                loadProxyFields()
                proxyHost.setText(text)
                if (u != Prefs.ssMethod) proxyUser.setText(u)
                if (p != Prefs.ssKey) proxyPass.setText(p)
                showProxy()
            }
        }
        return if (ssKind) readSsFields() else readSocksFields()
    }

    private fun showSsFields(c: SsConfig) {
        proxyHost.setText(c.host)
        proxyPort.setText(c.port.toString())
        proxyUser.setText(c.method)
        proxyPass.setText(c.password)
    }

    private fun readSsFields(): SsConfig? {
        var host = proxyHost.text.toString().trim().trimEnd('/')
        var port = proxyPort.text.toString().trim()
        SsLink.splitHostPort(host)?.takeIf { host.count { it == ':' } == 1 || host.startsWith('[') }?.let {
            host = it.first
            port = it.second.toString()
        }
        val p = port.toIntOrNull()
        val m = SsMethod.of(proxyUser.text.toString())
        val key = proxyPass.text.toString().trim()
        when {
            host.isEmpty() || ' ' in host -> toast("Nhập máy chủ Shadowsocks (vd 103.1.2.3), hoặc dán link ss://…")
            p == null || p !in 1..65535 -> toast("Cổng không hợp lệ (1–65535).")
            m == null -> toast("Kiểu mã hoá «${proxyUser.text.toString().trim()}» chưa hỗ trợ. App hỗ trợ: ${SsMethod.names}.")
            !Shadowsocks.supported(m) -> toast("Máy này không có ${m.id} (cần Android 9 trở lên) — đổi sang ${SsMethod.DEFAULT.id}.")
            else -> {
                try {
                    Shadowsocks.keys(m, key)
                } catch (e: IllegalArgumentException) {
                    toast(e.message ?: "Khoá không đúng.")
                    return null
                }
                val c = SsConfig(host, p, m.id, key, Prefs.proxyRemoteDns, Prefs.proxySitesOnly)
                showSsFields(c)
                return c
            }
        }
        return null
    }

    /** Đọc ô nhập SOCKS5; nhận cả dạng dán sẵn "socks5://user:pass@host:cổng" hoặc "host:cổng". Sai thì báo, trả null. */
    private fun readSocksFields(): SocksConfig? {
        var host = proxyHost.text.toString().trim().substringAfter("://").trimEnd('/')
        var port = proxyPort.text.toString().trim()
        var user = proxyUser.text.toString()
        var pass = proxyPass.text.toString()
        if ('@' in host) {
            val login = host.substringBeforeLast('@')
            host = host.substringAfterLast('@')
            user = login.substringBefore(':')
            pass = login.substringAfter(':', "")
        }
        if (host.count { it == ':' } == 1) {
            port = host.substringAfter(':')
            host = host.substringBefore(':')
        }
        val p = port.toIntOrNull()
        when {
            host.isEmpty() || ' ' in host -> toast("Nhập máy chủ proxy (vd 103.1.2.3).")
            p == null || p !in 1..65535 -> toast("Cổng proxy không hợp lệ (1–65535, vd 1080).")
            user.toByteArray().size > 255 || pass.toByteArray().size > 255 -> toast("Tên đăng nhập / mật khẩu tối đa 255 ký tự.")
            else -> {
                proxyHost.setText(host)
                proxyPort.setText(p.toString())
                proxyUser.setText(user)
                proxyPass.setText(pass)
                return SocksConfig(host, p, user, pass, Prefs.proxyRemoteDns, Prefs.proxySitesOnly)
            }
        }
        return null
    }

    private fun saveProxyFields(): Boolean {
        when (val c = readProxyFields()) {
            is SocksConfig -> {
                Prefs.proxyHost = c.host
                Prefs.proxyPort = c.port
                Prefs.proxyUser = c.user
                Prefs.proxyPass = c.pass
            }
            is SsConfig -> {
                Prefs.ssHost = c.host
                Prefs.ssPort = c.port
                Prefs.ssMethod = c.method
                Prefs.ssKey = c.password
            }
            else -> return false
        }
        return true
    }

    /** Thử proxy đang nhập (chưa cần lưu / bật): hỏi Cloudflare qua proxy, báo IP ra ngoài + thời gian. */
    private fun testProxy() {
        val c = readProxyFields() ?: return
        val t = ++proxyToken
        proxyResult.setTextColor(colorOf(R.color.text_dim))
        proxyResult.text = when (c) {
            is SsConfig -> "Đang kiểm tra Shadowsocks ${c.host}:${c.port}…"
            is SocksConfig -> "Đang kiểm tra proxy ${c.host}:${c.port}…"
            else -> ""
        }
        val start = System.currentTimeMillis()
        background({ if (c is SsConfig) Shadowsocks.check(c) else Socks5.check(c as SocksConfig) }) { r ->
            if (t != proxyToken) return@background
            val sec = "%.1f s".format((System.currentTimeMillis() - start) / 1000.0).replace('.', ',')
            r.onSuccess {
                proxyResult.setTextColor(colorOf(R.color.brand))
                proxyResult.text = "✓ Proxy chạy — IP ra ngoài $it, $sec." + if (Prefs.proxyOn) "" else " Nhấn «Proxy: Tắt» để bật."
            }.onFailure {
                proxyResult.setTextColor(0xFFFF6B6B.toInt())
                proxyResult.text = "✗ Proxy không chạy: ${it.message ?: it.javaClass.simpleName}"
            }
        }
    }

    private fun showServer() {
        serverBtn.text = "Server ưu tiên (${Site.hostOf(Prefs.baseUrl)}): ${Prefs.serverLabel(Site.hostOf(Prefs.baseUrl)) ?: "server đầu tiên"}"
    }

    private fun showSites() {
        recent.removeAllViews()
        val inflater = LayoutInflater.from(this)
        val resting = Feed.restingHosts()
        for (u in Prefs.sites) {
            val host = Site.hostOf(u) ?: u
            val restUntil = resting[host]
            val b = inflater.inflate(R.layout.item_button, recent, false) as TextView
            b.text = if (restUntil != null) "$host · Đang nghỉ tới ${Feed.restTime(restUntil)}" else host
            b.isActivated = u == Prefs.baseUrl
            b.setOnClickListener {
                url.setText(u)
                save()
            }
            val twin = if (restUntil != null) {
                Site.twinOf(u)?.takeIf { !Feed.resting(Site.hostOf(it) ?: it) }
            } else null
            if (twin != null) {
                val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
                col.addView(b)
                val twinBtn = inflater.inflate(R.layout.item_button, col, false) as TextView
                twinBtn.text = "Gợi ý bản song sinh: Thử ${Site.hostOf(twin)} →"
                twinBtn.setOnClickListener {
                    Prefs.baseUrl = twin
                    url.setText(twin)
                    showSites()
                    showServer()
                    toast("Đã chuyển sang ${Site.hostOf(twin)}")
                    test()
                }
                col.addView(twinBtn)
                recent.addView(col)
            } else {
                recent.addView(b)
            }
        }
        for (u in Prefs.missingPresets) {
            val b = inflater.inflate(R.layout.item_button, recent, false) as TextView
            b.text = "＋ ${Site.hostOf(u) ?: u}"
            b.setOnClickListener {
                Prefs.addSite(u)
                showSites()
                // Nút vừa bấm đã biến thành nút trang thường: đưa con trỏ về đúng nút đó
                recent.getChildAt(Prefs.sites.indexOf(u))?.requestFocus()
                toast("Đã thêm lại ${Site.hostOf(u)} vào danh sách trang phim.")
            }
            recent.addView(b)
        }
        // Dán một lần nhiều trang (như thêm danh sách kênh Truyền hình)
        val add = inflater.inflate(R.layout.item_button, recent, false) as TextView
        add.text = "＋ Thêm nhiều trang…"
        add.setOnClickListener { addSitesDialog() }
        recent.addView(add)
    }

    /**
     * Hộp dán nhiều trang phim (mỗi dòng / mỗi chữ một tên miền): thêm vào danh sách, không đổi trang đang dùng; trang đã có thì
     * bỏ qua. Không có trang mới thì báo ngay trong hộp để sửa.
     */
    private fun addSitesDialog() {
        val input = EditText(this).apply {
            hint = SitePaste.HINT
            isSingleLine = false
            minLines = 2
            maxLines = 6
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE or
                android.text.InputType.TYPE_TEXT_VARIATION_URI or android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI
            leaveWithUpDown()
        }
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(8), dp(24), 0)
            addView(input)
        }
        val d = android.app.AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
            .setTitle("Thêm trang phim")
            .setView(box)
            .setPositiveButton("Thêm", null)
            .setNegativeButton("Huỷ", null)
            .show()
        d.getButton(android.app.AlertDialog.BUTTON_POSITIVE).setOnClickListener {
            val r = Prefs.addSites(input.text.toString())
            if (r.added.isEmpty()) {
                input.showError(SitePaste.noneText(r.existing))
                return@setOnClickListener
            }
            d.dismiss()
            showSites()
            // Con trỏ về nút trang vừa thêm đầu tiên
            recent.getChildAt(Prefs.sites.indexOf(r.added.first()))?.requestFocus()
            toast(
                if (r.added.size == 1) {
                    "Đã thêm ${Site.hostOf(r.added.first())} vào danh sách trang phim" +
                        (if (r.existing > 0) " (bỏ qua ${r.existing} đã có)" else "") + "."
                } else {
                    SitePaste.addedText(r)
                },
            )
        }
        input.requestFocus()
        input.openKeyboard()
    }

    private fun removeCurrent() {
        val cur = Prefs.baseUrl
        val rest = Prefs.sites.filter { it != cur }
        if (rest.isEmpty()) {
            toast("Danh sách cần ít nhất một trang.")
            return
        }
        Prefs.sites = rest
        Prefs.baseUrl = rest.first()
        url.setText(rest.first())
        showSites()
        showServer()
        toast("Đã xoá ${Site.hostOf(cur)} — đang dùng ${Site.hostOf(rest.first())}")
    }

    private fun save() {
        val normalized = Prefs.normalizeUrl(url.text.toString())
        if (normalized == null) {
            toast("Link không hợp lệ. Ví dụ đúng: yanhh3d.ee")
            return
        }
        url.setText(normalized)
        if (normalized != Prefs.baseUrl || normalized !in Prefs.sites) {
            Prefs.baseUrl = normalized
            showSites()
            showServer()
        }
        toast("Đã lưu: ${Site.hostOf(normalized)}")
        test()
    }

    private fun confirmReplaceSite(old: String, new: String) {
        android.app.AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
            .setTitle("Trang chuyển hướng")
            .setMessage("${Site.hostOf(old)} chuyển hướng sang ${Site.hostOf(new)} nhưng không đọc được phim. Bạn có muốn đổi sang ${Site.hostOf(new)} không?")
            .setPositiveButton("Đổi link") { _, _ ->
                Prefs.replaceSite(old, new)
                url.setText(new)
                showSites()
                showServer()
                toast("Đã chuyển sang ${Site.hostOf(new)}.")
                test()
            }
            .setNegativeButton("Giữ nguyên", null)
            .show()
    }

    private fun test() {
        val base = Prefs.normalizeUrl(url.text.toString())
        if (base == null) {
            toast("Link không hợp lệ.")
            return
        }
        val host = Site.hostOf(base) ?: base
        val t = ++testToken
        result.visibility = View.VISIBLE
        result.setTextColor(colorOf(R.color.text_dim))
        result.text = "Đang kiểm tra $host…"
        background({ Site.home(base) }) { r ->
            if (t != testToken) return@background
            r.onSuccess { home ->
                val count = home.sections.sumOf { it.films.size }
                val movedTo = home.movedTo
                val moved = movedTo?.let { "\nTrang chuyển hướng sang ${Site.hostOf(it)}." } ?: ""
                if (count > 0) {
                    Feed.healthy(host)
                    result.setTextColor(colorOf(R.color.brand))
                    result.text = "✓ Kết nối được — đọc được $count phim, ${home.categories.size} thể loại.$moved"
                    if (movedTo != null) {
                        Prefs.replaceSite(base, movedTo)
                        url.setText(movedTo)
                        showServer()
                        toast("Trang đã chuyển sang ${Site.hostOf(movedTo)} — đã tự cập nhật link.")
                    }
                    showSites()
                } else {
                    result.setTextColor(colorOf(R.color.focus))
                    result.text = "Kết nối được nhưng không đọc được danh sách phim (trang khác giao diện?). " +
                        "Vẫn có thể dùng mục «Duyệt web».$moved"
                    if (movedTo != null) confirmReplaceSite(base, movedTo)
                }
            }.onFailure {
                Feed.failed(host)
                showSites()
                result.setTextColor(0xFFFF6B6B.toInt())
                result.text = "✗ Không kết nối được: ${it.friendly()}"
            }
        }
    }
    private fun toast(s: String) = Toast.makeText(this, s, Toast.LENGTH_LONG).show()
}
