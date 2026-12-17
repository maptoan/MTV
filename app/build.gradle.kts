import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// Khoá ký bản release: keys/ky.properties (build.ps1 tự tạo lần đầu). Thiếu thì ký bằng khoá debug.
val kyFile = rootProject.file("keys/ky.properties")
val ky = Properties().apply { if (kyFile.exists()) kyFile.inputStream().use { load(it) } }

android {
    namespace = "vn.mtv.tv"
    compileSdk = 35

    defaultConfig {
        applicationId = "vn.mtv.tv"
        // Android 5.0 trở lên: chạy được cả trên các TV box đời cũ.
        minSdk = 21
        targetSdk = 35
        versionCode = 48
        versionName = "2.24"
        // Thử cập nhật OTA với bản giả số hiệu cao hơn: gradlew assembleDebug -Pvc=5 -Pvn=1.4
        (findProperty("vc") as String?)?.let { versionCode = it.toInt() }
        (findProperty("vn") as String?)?.let { versionName = it }

        // Nơi app hỏi bản phát hành mới nhất (GitHub Releases của repo)
        buildConfigField("String", "UPDATE_URL", "\"https://api.github.com/repos/maptoan/MTV/releases/latest\"")

        // Mã hồ sơ NextDNS của app (DNS mã hoá, xem Doh.kt): tệp keys/nextdns.txt — không đưa lên git. Không có tệp thì chuỗi
        // DNS mã hoá bắt đầu từ Cloudflare.
        val nextDnsId = rootProject.file("keys/nextdns.txt").takeIf { it.exists() }?.readText()?.trim().orEmpty()
        require(nextDnsId.matches(Regex("[a-z0-9]*"))) { "keys/nextdns.txt: mã NextDNS chỉ gồm chữ thường và số" }
        buildConfigField("String", "NEXTDNS_ID", "\"$nextDnsId\"")

        // GeckoView có thư viện native lớn: gói ARM 32-bit (TV box) + 64-bit (điện thoại chỉ chạy 64-bit) — APK ~155 MB (anh chọn)
        ndk { abiFilters += listOf("armeabi-v7a", "arm64-v8a") }
    }
    signingConfigs {
        if (kyFile.exists()) {
            create("chimto") {
                storeFile = rootProject.file(ky.getProperty("storeFile"))
                storePassword = ky.getProperty("storePassword")
                keyAlias = ky.getProperty("keyAlias")
                keyPassword = ky.getProperty("keyPassword")
            }
        }
    }
    buildFeatures { buildConfig = true }
    buildTypes {
        // Bản gỡ lỗi cài song song với bản thật (vn.mtv.tv.debug), bật gỡ lỗi WebView để đo / soi qua DevTools
        debug {
            applicationIdSuffix = ".debug"
            versionNameSuffix = "-debug"
            // Bản gỡ lỗi hỏi máy chủ giả trên máy tính (adb reverse tcp:8765 tcp:8765) để thử OTA mà không phát hành thật
            buildConfigField("String", "UPDATE_URL", "\"http://127.0.0.1:8765/latest.json\"")
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("chimto") ?: signingConfigs.getByName("debug")
        }
    }
    compileOptions {
        // jsoup dùng API Java 8 (java.util.function…) không có sẵn dưới Android 7.
        isCoreLibraryDesugaringEnabled = true
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    dependenciesInfo { includeInApk = false; includeInBundle = false }
    // Test JVM gọi Site.parse* — các lớp Android (LruCache…) trả về giá trị mặc định
    testOptions { unitTests.isReturnDefaultValues = true }
    // Bộ kiểm tra LiveData của androidx.lifecycle (kéo theo GeckoView) văng trên AGP 8.7 — app không dùng LiveData
    lint { disable += "NullSafeMutableLiveData" }
}

dependencies {
    implementation("androidx.recyclerview:recyclerview:1.3.2")
    implementation("org.jsoup:jsoup:1.18.1")
    // ProxyController: cho WebView đi qua proxy SOCKS5 (1.14 là bản cuối còn chạy Android 5; 1.15+ cần Android 6+)
    implementation("androidx.webkit:webkit:1.14.0")
    // Engine Gecko (Firefox) cho trang bật lớp chống bot của Cloudflare chặn WebView (WebFetch.kt) — chỉ chạy khi gặp trang đó
    implementation("org.mozilla.geckoview:geckoview:141.0.20250806102122")
    // Truyền hình (IPTV, LiveActivity): ExoPlayer phát HLS / DASH / HTTP-FLV / TS liền / đài radio MP3 · AAC (tên bài ICY) bằng
    // bộ giải mã phần cứng — trình phát WebView (hls.js) chỉ phát HLS. 1.5.x là bản cuối còn chạy Android 5.
    implementation("androidx.media3:media3-exoplayer:1.5.1")
    implementation("androidx.media3:media3-exoplayer-hls:1.5.1")
    implementation("androidx.media3:media3-exoplayer-dash:1.5.1")
    implementation("androidx.media3:media3-ui:1.5.1")
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.2")
    testImplementation("junit:junit:4.13.2")
    // org.json của Android trong test JVM chỉ là vỏ rỗng — NextSite đọc JSON nên test cần bản thật
    testImplementation("org.json:json:20240303")
    // Chỉ cho test (không vào APK): đọc lại mã QR app tự vẽ (QrTest)
    testImplementation("com.google.zxing:core:3.5.3")
}
