<div align="center">

<img src=".github/banner.png" alt="BreakBuddy — cứ 20 phút, nhìn xa 6 m trong 20 giây" width="100%">

**Chú mèo pixel nhỏ trên màn hình, giúp bạn giữ gìn đôi mắt.**

Windows 10/11 · macOS 12+ · Tauri 2 · Rust · React · v0.1.0

[English](README.md) · [Tiếng Việt](README.vi.md)

</div>

---

> **20 phút** dùng máy thật → nhìn ra **6 m (20 feet)** trong **20 giây**.
> Chỉ chạy trong khay, chỉ lưu trên máy, mèo pixel trên màn hình là tuỳ chọn, không cần tài khoản.

| Khía cạnh | Chi tiết |
|---|---|
| Nhịp mặc định | 20 phút dùng thật → nghỉ mắt 20 giây |
| Chạy dưới dạng | Ứng dụng khay hệ thống + mèo pixel tuỳ chọn |
| Chế độ mèo | `Đi dạo` (quanh mép dưới), `Cố định góc`, hoặc `Tắt` |
| Nền tảng | Windows 10/11, macOS 12+ |
| Lưu trữ | Cài đặt JSON + thống kê SQLite, đều trên máy này |
| Mạng | Không — không tài khoản, không telemetry |

---

**Mục lục:** [Vì sao 20-20-20](#vì-sao-20-20-20) · [Tính năng](#tính-năng) · [Cài đặt](#tải-và-cài-đặt) · [Khởi động cùng máy](#khởi-động-cùng-máy-tính) · [Tự build](#tự-build-từ-mã-nguồn) · [Cách hoạt động](#cách-hoạt-động) · [Tuỳ chọn](#tuỳ-chọn) · [Quyền riêng tư](#dữ-liệu-và-quyền-riêng-tư) · [Xử lý sự cố](#xử-lý-sự-cố)

### Ứng dụng này là gì

BreakBuddy đếm thời gian bạn thật sự ngồi trước màn hình — không phải thời gian máy tính
bật — rồi nhắc bạn nhìn ra xa trước khi mắt bắt đầu mỏi. App nằm trong khay hệ thống,
không cướp focus và chạy hoàn toàn ngoại tuyến.

Bộ đếm nằm trong lõi Rust nên vẫn tiếp tục chạy dù bạn đóng hết cửa sổ.

> **Cố ý làm nhỏ.** App chỉ làm một việc: nhắc bạn cho mắt nghỉ. Đây không phải thiết bị
> y tế, không chẩn đoán và không chữa bệnh.

### Vì sao 20-20-20

Nhìn màn hình nhiều giờ không làm hỏng mắt, nhưng chắc chắn làm mắt khó chịu. American
Academy of Ophthalmology nói thẳng: mỏi mắt số (digital eye strain) "gặp ở mọi lứa tuổi",
với các dấu hiệu quen thuộc là mờ mắt, nhức, khô và chảy nước mắt. Một nguyên nhân đo được
là tần suất chớp mắt — bình thường khoảng 15 lần/phút, nhưng trước màn hình chỉ còn
**5–7 lần/phút**.

Cách xử lý được dạy phổ biến là **quy tắc 20-20-20**:

> Cứ **20 phút**, nhìn một vật cách **6 m (20 feet)** trong ít nhất **20 giây**.

American Optometric Association khuyến nghị đúng như vậy, và thêm một lần nghỉ dài 15 phút
sau hai giờ dùng liên tục. BreakBuddy mặc định chu kỳ 20 phút, còn các gợi ý nghỉ chính là
phần thực hành của lời khuyên: chớp mắt, nhìn xa, thả lỏng vai, uống nước.

**Một lưu ý thẳng thắn.** Quy tắc này là hướng dẫn lâm sàng, chưa phải chân lý đã ngã ngũ.
Nghiên cứu năm 2023 trên *Optometry and Vision Science* (Johnson & Rosenfield) cho 30 người
đọc liên tục 40 phút với các lần nghỉ cách nhau 5, 10, 20 hoặc 40 phút và thấy nghỉ theo
lịch **không tạo khác biệt có ý nghĩa** về triệu chứng, tốc độ đọc hay độ chính xác. Đó là
một nghiên cứu nhỏ, ngắn, đối lại nhiều thập kỷ thực hành lâm sàng — thói quen vẫn hợp lý,
nhưng đừng coi chiếc đồng hồ nhắc là cách chữa bệnh. Nếu mắt bạn thường xuyên đỏ, mờ, chảy
nước, sợ ánh sáng hoặc đau, hãy đi khám mắt.

Nguồn đầy đủ: [Tài liệu tham khảo](#tài-liệu-tham-khảo).

### Tính năng

**Chế độ nhắc nhở (mặc định)**

- Chỉ tính thời gian dùng thật: tạm dừng sau 2 phút không thao tác, khi khoá màn hình hoặc
  máy ngủ, và đặt lại sau khi rời máy 5 phút trở lên (một lần nghỉ tự nhiên).
- Sau 20 phút dùng thật, một thẻ bóng thoại pixel 320×296 hiện ngay trên chú mèo (hoặc
  ở góc màn hình bạn chọn) kèm gợi ý nghỉ luân phiên. Thẻ không tự tắt và không nhận
  focus bàn phím.
- `Đã nghỉ` đặt lại bộ đếm và bắt đầu chu kỳ mới. Có tuỳ chọn "nhắc lại sau 5 phút".
- Thẻ chưa được xác nhận sẽ có tiếng chuông nhẹ và một lần rung nhẹ, lặp tối đa mỗi 5 phút.

**Mèo đồng hành trên màn hình (tuỳ chọn)**

- Bộ sprite mèo mướp cam `32×32` phong cách Stardew (hiển thị sắc nét `96×96`) đi dạo
  dọc mép dưới màn hình (`Đi dạo`), ngồi cố định (`Cố định góc`) hoặc tắt (`Tắt`).
- Mèo đứng dậy mượt mà và đi dạo giữa các lần nhắc, rồi cuộn tròn ngủ kèm chữ `Z` pixel
  nhẹ nhàng khi tạm dừng hoặc ngoài giờ làm việc.
- Bấm vào mèo bất cứ lúc nào để dừng bước, hiện bong bóng `"meow meow!"`, tim pixel và
  tiếng rừ nhẹ khi đang bật âm thanh.

**Chế độ Pomodoro (tuỳ chọn)**

- Tập trung → nhắc "bắt đầu nghỉ" → đếm ngược giờ nghỉ → nhắc "quay lại làm việc".
- Vòng tiến trình và các chấm chu kỳ; cứ mỗi N phiên tập trung sẽ tới lần nghỉ dài.
- Mặc định nhắc 20 phút vẫn chạy song song khi đang tập trung; tắt ở
  Cài đặt → Pomodoro nếu chỉ muốn theo phiên tập trung.

**Xung quanh bộ đếm**

- Icon khay phản ánh đang đếm / tạm dừng / đang nhắc, kèm tooltip và menu
  (Đã nghỉ xong · Tạm dừng 30 phút · 1 giờ · đến mai · Tiếp tục · Cài đặt · Thống kê · Thoát).
- Khởi động cùng máy, giới hạn khung giờ làm việc, hoãn nhắc khi có ứng dụng toàn màn hình.
- Chỉ chạy một bản: mở lại chỉ đưa cửa sổ Cài đặt lên.
- Thống kê hằng ngày và biểu đồ 7 ngày: số lần nhắc, số lần đã nghỉ, thời gian dùng máy, số
  vòng pomodoro và chuỗi ngày liên tiếp.
- Tiếng Anh / Tiếng Việt, giao diện sáng / tối / theo hệ thống, áp dụng ngay.
- Phím tắt toàn cục `Ctrl/Cmd+Shift+B` để xác nhận đã nghỉ.

### Tải và cài đặt

Tải bộ cài phù hợp từ [Releases](https://github.com/khanv02/eyes-20-reminder/releases):

| Nền tảng | Tệp | Cài vào / Nơi chạy |
|---|---|---|
| Windows 10/11 | `BreakBuddy.exe` (độc lập) | Bản chạy trực tiếp — để ở một thư mục cố định và mở thẳng |
| Windows 10/11 | `BreakBuddy_0.1.0_x64-setup.exe` (NSIS) | `%LOCALAPPDATA%\BreakBuddy` |
| Windows 10/11 | `BreakBuddy_0.1.0_x64_en-US.msi` | Program Files |
| macOS 12+ | `.dmg` | `/Applications` |
| Android 8.0+ | `BreakBuddy-0.1.0-android.apk` | Cài trực tiếp APK (thông báo Pop Cat chuẩn, không xin quyền vẽ đè hay mạng) |

App khởi động trong khay, không mở cửa sổ nào. Mở **Cài đặt** từ menu khay để chọn chu kỳ
nhắc, góc hiển thị, ngôn ngữ và giao diện.

### Khởi động cùng máy tính

1. **Bật trong ứng dụng (khuyên dùng):** Bấm icon BreakBuddy dưới khay hệ thống → **Cài đặt → Chung → Khởi động cùng máy** (mặc định bật). Ứng dụng sẽ tự đăng ký vào `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Windows) hoặc LaunchAgent (macOS), trỏ tới file bản release.
   - Lưu ý: Bản dev/debug (`npm run tauri dev`) chủ động bỏ qua bước đăng ký khởi động cùng máy để không ghi đè mục Startup của bản release hay bật lên bị lỗi khi không chạy Vite.
2. **Khi dùng bản `BreakBuddy.exe` độc lập hoặc đổi thư mục:** Đặt file `BreakBuddy.exe` ở một thư mục cố định (tránh thư mục tạm) rồi mở chạy 1 lần từ vị trí đó để ứng dụng tự cập nhật đường dẫn khởi động mới.
3. **Kiểm tra hoặc bật thủ công trên Windows:**
   - Mở **Task Manager** (`Ctrl+Shift+Esc`) → tab **Startup apps**, kiểm tra mục **BreakBuddy** đang ở trạng thái **Enabled**.
   - Cách dự phòng thủ công: nhấn `Win + R` → gõ `shell:startup` → Enter, rồi tạo Shortcut của `BreakBuddy.exe` dán vào thư mục vừa mở.

### Tự build từ mã nguồn

**Yêu cầu**

| Nền tảng | Cần có |
|---|---|
| Windows 10/11 | Rust 1.85+, MSVC Build Tools (workload C++), WebView2 runtime, Node 20+ |
| macOS 12+ | Rust 1.85+, Xcode command line tools, Node 20+ |

**Chạy thử**

```bash
npm install
npm run tauri dev        # chỉ chạy trong khay, không có cửa sổ chính
```

**Đóng gói bộ cài** — tạo `.msi` + NSIS `.exe` trên Windows, `.dmg` / `.app` trên macOS:

```bash
npm run tauri build
# Kết quả trên Windows: src-tauri/target/release/bundle/{msi,nsis}/
```

**Kiểm thử**

```bash
cd src-tauri && cargo test   # máy trạng thái engine, gộp cài đặt, thống kê
npm run build                # tsc + vite build bản production
```

**Android Native (`android/`)** — xem [BreakBuddy_Android_SPEC.md](BreakBuddy_Android_SPEC.md) (cần JDK 17/21 và Android SDK 35):

```bash
cd android
./gradlew :app:testDebugUnitTest :app:assembleRelease
# File APK xuất ra: android/app/build/outputs/apk/release/app-release.apk
```

### Cách hoạt động

```
Ứng dụng Tauri
├─ Lõi Rust (giữ toàn bộ phần đếm giờ)
│  ├─ idle.rs       số giây nhàn rỗi của OS (GetLastInputInfo / CGEventSource…), kiểm tra toàn màn hình
│  ├─ engine.rs     máy trạng thái: Working · Paused · Reminding · Snoozed · Focus · Break…
│  ├─ windows.rs    đặt popup trên màn hình chứa con trỏ, cửa sổ cài đặt/thống kê
│  ├─ tray.rs       icon trạng thái, tooltip, menu
│  ├─ settings.rs   tệp cài đặt JSON, gộp bản vá lồng nhau
│  └─ stats.rs      phiên trong SQLite, tổng hợp 7 ngày, chuỗi ngày
└─ Giao diện React (webview)
   ├─ views/Popup   mèo đồng hành, hiệu ứng pixel và thẻ bóng thoại nhắc nghỉ
   ├─ lib/pixelfx   hiệu ứng hạt pixel (tim khi vuốt ve, tia sáng nhắc nghỉ, Zzz ngủ)
   ├─ views/Settings Chung · Nhắc nhở · Pomodoro · Giao diện
   └─ views/Stats   thẻ hôm nay, biểu đồ 7 ngày, chuỗi ngày
```

Lõi chạy tick mỗi giây bằng `Instant` đơn điệu, không dùng giờ hệ thống, nên việc máy ngủ/thức
hay đổi giờ không thể làm sai bộ đếm. Mỗi tick chỉ cộng tối đa 5 giây, và khoảng trống dài hơn
ngưỡng nghỉ tự nhiên được tính là thời gian rời máy. Popup được đồng bộ từ snapshot mỗi giây,
nên chỉ có một nguồn sự thật cho những gì hiển thị trên màn hình.

#### Hợp đồng IPC

| Chiều | Tên | Dữ liệu |
|---|---|---|
| Rust → UI | `timer:tick` | `{ state, activeSec, remainingSec, progress, cycle, cycles, popup, eyeBreak, outsideWorkHours }` |
| Rust → UI | `timer:remind` | `{ kind: "work" \| "break" \| "resume", tip }` |
| Rust → UI | `timer:nudge` | — (popup rung, phát lại chuông) |
| Rust → UI | `pet:walk` | `{ walking, dir }` (điều khiển mèo đi dạo) |
| Rust → UI | `settings:changed` | toàn bộ object cài đặt |
| Rust → UI | `stats:changed` | — (cửa sổ thống kê tải lại) |
| UI → Rust | `complete_break` (hành động chính: bắt đầu nghỉ khi được nhắc, ngược lại là Đã nghỉ), `snooze`, `pause`, `resume_timer` | xem đặc tả §6 |
| UI → Rust | `get_settings`, `update_settings`, `get_stats`, `get_snapshot`, `get_reminder` | — |
| UI → Rust | `open_settings`, `open_stats`, `pet_cat`, `open_pet_menu`, `drag_pet`, `end_drag_pet` | — |

#### Phím tắt

| Phím tắt | Hành động |
|---|---|
| `Ctrl/Cmd+Shift+B` | Đã nghỉ (xác nhận lời nhắc / kết thúc giờ nghỉ) |

Popup được tạo với `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, nên có thể bấm chuột nhưng không
bao giờ nhận focus bàn phím. Vì thế đường bàn phím là phím tắt toàn cục, không phải `Enter`.

### Tuỳ chọn

Lưu dạng JSON tại `%APPDATA%\com.breakbuddy.app\settings.json` (Windows) hoặc
`~/Library/Application Support/com.breakbuddy.app/settings.json` (macOS). Tệp thiếu khoá được
gộp với giá trị mặc định, nên tệp cũ hoặc sửa tay vẫn dùng được.

| Khoá | Mặc định | Ý nghĩa |
|---|---|---|
| `mode` | `reminder` | `reminder` hoặc `pomodoro` |
| `workMinutes` | `20` | Số phút dùng thật trước khi nhắc |
| `idleThresholdSec` | `120` | Số giây nhàn rỗi trước khi tạm dừng |
| `naturalBreakSec` | `300` | Số giây rời máy được tính là đã nghỉ và đặt lại bộ đếm |
| `popupCorner` | `bottom-right` | `top-left`, `top-right`, `bottom-left`, `bottom-right` |
| `sound` | `true` | Phát chuông khi nhắc |
| `snoozeEnabled` / `snoozeMinutes` | `true` / `5` | Nút "Nhắc lại sau …" |
| `pomodoro` | `{focus:25, short:5, long:15, cycles:4}` | Thời lượng pomodoro |
| `reminderWithPomodoro` | `true` | Vẫn nhắc 20 phút trong phiên tập trung |
| `autostart` | `true` | Khởi động cùng máy |
| `theme` | `system` | `light`, `dark`, `system` |
| `language` | `en` | `en`, `vi` |
| `workHours` | `null` | `{start:"09:00", end:"18:00"}`; chỉ nhắc trong khoảng này |
| `doNotDisturbFullscreen` | `true` | Hoãn nhắc khi ứng dụng toàn màn hình đang bật |
| `companion` | `"roam"` | `"roam"`, `"corner"`, hoặc `"off"` cho mèo pixel trên màn hình |
| `petAnchor` | `null` | `{xRatio, bottomOffset}` vị trí mèo tự kéo trên màn hình |

### Dữ liệu và quyền riêng tư

- Cài đặt: tệp JSON ở trên. Thống kê: `breakbuddy.db` (SQLite) trong cùng thư mục dữ liệu
  của app. Cả hai được tạo ở lần chạy đầu tiên.
- Chỉ đọc số giây nhàn rỗi của OS và vị trí con trỏ (để chọn màn hình).
- Không ghi phím gõ, không chụp màn hình, không đọc tiêu đề cửa sổ, không gọi mạng, không
  telemetry.
- Gỡ cài đặt sẽ để lại hai tệp này; xoá cả thư mục nếu muốn đặt lại mọi thứ.

### Xử lý sự cố

- **Sau 20 phút không thấy popup** — xem tooltip ở khay. Bộ đếm tạm dừng khi bạn không thao
  tác, khi ngoài `workHours`, khi bị tạm dừng từ menu khay, hoặc khi
  `doNotDisturbFullscreen` đang bật và có ứng dụng toàn màn hình đang focus.
- **Popup hiện sai màn hình** — popup đi theo màn hình chứa con trỏ chuột tại thời điểm nó
  xuất hiện.
- **Khởi động cùng máy không hoạt động** — bật/tắt `Khởi động cùng máy` trong Cài đặt một
  lần; mục khởi động sẽ được ghi lại ở lần thay đổi cài đặt kế tiếp.
- **Đặt lại mọi thứ** — thoát app rồi xoá `%APPDATA%\com.breakbuddy.app` (Windows) hoặc thư
  mục dữ liệu tương đương.

### Cấu trúc dự án

```
.
├─ src/                        giao diện React
│  ├─ main.tsx                 điểm vào webview
│  ├─ App.tsx                  định tuyến cửa sổ (popup / cài đặt / thống kê)
│  ├─ store.ts                 store Zustand + đăng ký sự kiện Tauri
│  ├─ index.css                theme Tailwind, bóng thoại pixel & hoạt ảnh mèo
│  ├─ views/Popup.tsx          hoạt ảnh mèo đồng hành & thẻ bóng thoại nhắc nghỉ
│  ├─ views/PixelFxOverlay.tsx canvas hiệu ứng pixel (tim, tia sáng & Zzz khi ngủ)
│  ├─ views/Settings.tsx       các mục cài đặt, áp dụng ngay
│  ├─ views/Stats.tsx          thẻ hôm nay, biểu đồ 7 ngày, chuỗi ngày
│  ├─ lib/pixelfx/             hiệu ứng hạt pixel tuỳ biến từ patch-gg/pixelfx
│  └─ lib/i18n/{en,vi}.json    toàn bộ chuỗi giao diện
├─ src-tauri/
│  ├─ src/main.rs              điểm vào của binary
│  ├─ src/lib.rs               vòng tick 1 Hz, lệnh IPC, nối tray/autostart
│  ├─ src/engine.rs            máy trạng thái bộ đếm + unit test
│  ├─ src/idle.rs              helper nhàn rỗi / toàn màn hình theo nền tảng
│  ├─ src/windows.rs           đặt popup, mèo đi dạo mượt và quản lý cửa sổ
│  ├─ src/tray.rs              trạng thái icon khay và menu
│  ├─ src/settings.rs          đọc/lưu/gộp cài đặt
│  ├─ src/stats.rs             thống kê SQLite và chuỗi ngày
│  ├─ icons/                   icon app + icon khay (working / paused / reminding)
│  ├─ capabilities/            quyền Tauri tối thiểu cho ba cửa sổ
│  └─ tauri.conf.json          không mở cửa sổ khi khởi động; cửa sổ tạo khi cần
├─ public/
│  ├─ mascots/                 16 sprite mèo mướp SVG 32×32 có thể thay thế
│  └─ chime.wav                tiếng chuông hai nốt nhẹ
├─ .github/banner.png          banner ở đầu tệp này
├─ installers/                 bộ cài Windows đóng gói sẵn (NSIS + MSI)
├─ README.md                   English
├─ README.vi.md                Tiếng Việt (tệp này)
└─ BreakBuddy_SPEC.md          đặc tả sản phẩm và kỹ thuật
```

### Khác biệt có chủ đích so với đặc tả

- Đặc tả để `mode` loại trừ nhau; ở đây lời nhắc 20 phút vẫn chạy trong phiên tập trung
  (`reminderWithPomodoro`, mặc định bật, có thể tắt). Lần nghỉ mắt không đặt lại thời gian
  tập trung và được lưu là phiên `reminder`, không phải một vòng pomodoro.
- Cài đặt dùng một store JSON nhỏ viết bằng Rust và thống kê dùng `rusqlite` thay cho
  `tauri-plugin-store` / `tauri-plugin-sql`. Toàn bộ logic đếm giờ và CSDL nằm trong Rust,
  nên webview không cần quyền truy cập CSDL.
- i18n dùng bộ nạp từ điển ~20 dòng thay cho i18next (bớt một phụ thuộc).
- Không có auto-updater; đặc tả xếp mục này là tuỳ chọn / v1.1.
- Nhận diện nhàn rỗi trên macOS đã viết nhưng chưa build hay kiểm thử trên macOS trong kho
  mã này. Nhận diện chia sẻ màn hình (không có trong đặc tả) chưa được làm.

### Tài liệu tham khảo

- American Academy of Ophthalmology — [Computers, Digital Devices, and Eye Strain](https://www.aao.org/eye-health/tips-prevention/computer-usage). Tần suất chớp mắt, triệu chứng, khoảng cách và tư thế màn hình, chói loá.
- American Optometric Association — [Computer vision syndrome (Digital eye strain)](https://www.aoa.org/healthy-eyes/eye-and-vision-conditions/computer-vision-syndrome). Quy tắc 20-20-20, nghỉ giữa giờ, ergonomics.
- Johnson S, Rosenfield M. [20-20-20 Rule: Are These Numbers Justified?](https://doi.org/10.1097/opx.0000000000001971) *Optometry and Vision Science*, 2023. Nghiên cứu cho kết quả phủ định đã nêu ở trên.
- Pucker AD, Kerr AM, Sanderson JA, Lievens C. [Digital Eye Strain: Updated Perspectives](https://doi.org/10.2147/opto.s412382) *Clinical Optometry*, 2024. Tổng quan về tỷ lệ mắc, triệu chứng và các can thiệp được nghiên cứu nhiều nhất.

Các tổ chức trên không bảo trợ hay liên kết với dự án này.
