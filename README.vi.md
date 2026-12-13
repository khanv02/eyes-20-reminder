<div align="center">

<img src=".github/banner.png" alt="BreakBuddy — mỗi 20 phút, nhìn ra xa 6 m trong 20 giây" width="100%">

**Ứng dụng nhắc nghỉ mắt 20-20-20 nhẹ nhàng cùng mèo pixel đồng hành.**

Windows 10/11 · Android 8.0+ · 100% Ngoại tuyến

[English](README.md) · [Tiếng Việt](README.vi.md)

</div>

---

Mỗi **20 phút** dùng màn hình liên tục, BreakBuddy nhắc bạn nhìn ra xa **6 m (20 feet)** trong **20 giây**.

### Tải về

Tải bản mới nhất tại [Releases](https://github.com/khanv02/eyes-20-reminder/releases):

- **Windows 10/11:** Chạy thẳng bản portable **`BreakBuddy.exe`**, hoặc cài bằng **`BreakBuddy_0.1.0_x64-setup.exe`** / **`.msi`**. Tự chạy gọn trong khay hệ thống khi mở máy.
- **Android 8.0+:** Cài **`BreakBuddy-0.1.0-android.apk`**, mở app lần đầu và bật quyền **Thông báo** (Android 13+).

### Tính năng

- **Chỉ đếm lúc dùng máy:** Tự tạm dừng khi không thao tác, khoá màn hình hoặc ngủ máy; tự đặt lại sau 5 phút rời máy.
- **Mèo pixel (Windows, tuỳ chọn):** Mèo mướp đi dạo mép màn hình, đứng góc, hoặc tắt (`Đi dạo` / `Cố định góc` / `Tắt`), ngủ khi tạm dừng và luôn nổi trên cửa sổ khác không cướp focus.
- **Pomodoro & Thống kê (Windows):** Tuỳ chọn chế độ Pomodoro cùng biểu đồ ngày nghỉ và chuỗi ngày.
- **Thông báo Pop Cat (Android):** Nhắc nghỉ ngay trên thanh thông báo với nút **Đã nghỉ ✓** và **+5 phút** (`0%` CPU khi tắt màn hình, không xin quyền vẽ đè hay mạng).
- **Riêng tư & song ngữ:** 100% ngoại tuyến, không tài khoản, **Tiếng Việt / English**, **Sáng / Tối / Theo hệ thống**.

### Điều khiển nhanh (Windows)

| Thao tác | Tác dụng |
|---|---|
| **Chuột trái vào mèo** | Vuốt ve (tim bay & tiếng gừ nhẹ) |
| **Kéo mèo** | Di chuyển tới vị trí bất kỳ trên màn hình |
| **Chuột phải (`M2`)** | Trạng thái, Cài đặt, Thống kê, Tạm dừng, Đặt lại vị trí, Ẩn, Thoát |
| **`Ctrl + Shift + B`** | Xác nhận **Đã nghỉ ✓** ở bất kỳ đâu |

### Lưu ý nhanh

- **Chơi game (Windows):** Tắt **Cài đặt → Nhắc nhở → Hoãn khi có ứng dụng toàn màn hình** (mặc định đã tắt) và để game ở chế độ **Borderless Windowed (Không viền)** nếu muốn mèo nổi trên game.
- **Pin Android:** Trên Xiaomi / Oppo / Samsung, mở **Cài đặt pin** trong app và chọn **Không hạn chế** nếu thông báo bị ngưng khi chạy nền.
- **Đặt lại dữ liệu (Windows):** Thoát BreakBuddy và xoá thư mục `%APPDATA%\com.breakbuddy.app`.

*BreakBuddy là công cụ nhắc nhở thói quen, không phải thiết bị y tế.*

<details>
<summary>Tự biên dịch từ mã nguồn</summary>

```bash
# Desktop (Node 20+, Rust 1.85+)
npm install && npm run tauri build

# Android (JDK 17/21, Android SDK 35)
cd android && ./gradlew :app:testDebugUnitTest :app:assembleRelease
```

</details>
