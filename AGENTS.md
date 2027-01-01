# Sky Wallpaper: hướng dẫn cho AI

App hình nền động nhẹ RAM viết bằng Rust (Direct3D 11/DXVA + DirectComposition trên Windows; nền tảng VA-API/Wayland trên Linux). Đây là bản fork của người dùng ([thahnpahm/sky-wallpaper](https://github.com/thahnpahm/sky-wallpaper), **public**), tách từ [HordSky/sky-wallpaper](https://github.com/HordSky/sky-wallpaper) **v1.2.7**. Trả lời người dùng bằng tiếng Việt; mã nguồn, chú thích và commit theo repo gốc.

Đọc trước khi sửa: `README.md` (kiến trúc, định dạng `.rwp`, cách build), `rust-wallpaper/README.md`, `linux/README.md` (khi đụng phần Linux).

## Bản đồ

| Đường dẫn | Là gì |
|---|---|
| `rust-wallpaper/crates/rwp-common/` | Cài đặt (`settings.rs`), đường dẫn (`paths.rs`), IPC (`ipc.rs`), định dạng `.rwp` (`format.rs`, `v2.rs`), phím tắt, đa ngôn ngữ |
| `rust-wallpaper/crates/rwp-compiler/` | Chuyển mã video sang `.rwp` v2/v3 (Media Foundation trên Windows, `ffmpeg` trên Linux) |
| `rust-wallpaper/crates/rwp-player/` | Tiến trình phát nền tối giản (D3D11/DXVA + DirectComposition trên Windows, VA-API/Wayland/X11 trên Linux) |
| `rust-wallpaper/crates/rwp-studio/` | Giao diện quản lý (egui/eframe), tải/cập nhật từ GitHub (`online.rs`, `online_linux.rs`), thao tác nền (`worker.rs`) |
| `rust-wallpaper/crates/rwp-switcher/` | Overlay 3D đổi nhanh hình nền qua phím tắt toàn cục |
| `rust-wallpaper/crates/rwp-h264/`, `rwp-hevc/` | Parser bitstream H.264/HEVC và đóng gói tham số DXVA |
| `rust-wallpaper/installer/sky-wallpaper.nsi` | Script đóng gói bộ cài NSIS (cài theo user, không cần quyền Admin) |

## Lệnh

Chạy trong bản sao git (xem Quy tắc), **không build thẳng trong thư mục OneDrive** để tránh đồng bộ `target/`. Máy dùng toolchain `x86_64-pc-windows-gnu`, và GNU `windres` (được `embed-resource` gọi) lỗi nếu `OUT_DIR` nằm trong đường dẫn có dấu cách (`AI workspace`). Luôn đặt `CARGO_TARGET_DIR` sang thư mục không có dấu cách khi chạy `cargo`:

```powershell
$env:CARGO_TARGET_DIR = "$HOME\.cache\sky-wallpaper-target"
cargo test --workspace --locked
cargo build --release --locked -p rwp-studio -p rwp-player -p rwp-switcher
```

Chạy các lệnh `cargo` bên trong `rust-wallpaper/`.

**Đóng gói bộ cài NSIS** (cần `winget install NSIS.NSIS`):

```powershell
$bin  = "$HOME\.cache\sky-wallpaper-target\release"
$icon = (Resolve-Path "crates\rwp-studio\sky.ico").Path
$nsi  = (Resolve-Path "installer\sky-wallpaper.nsi").Path
$out  = "$HOME\.cache\sky-wallpaper-target\SkyWallpaper-<ver>-setup.exe"
& "C:\Program Files (x86)\NSIS\makensis.exe" "-DBIN=$bin" "-DICON=$icon" "-DOUT=$out" $nsi
```

## Đã sửa so với bản gốc

- **Chống nháy lúc mở máy trên Windows** (`rwp-player/src/app.rs`, `desktop.rs`):
  - Gộp các sự kiện `TaskbarCreated`, `WM_DISPLAYCHANGE`, `Recheck` trùng trong cùng một nhịp xử lý (`coalesce_events`) mà vẫn giữ nguyên các sự kiện phím tắt/tương tác.
  - Khi nhận `TaskbarCreated`, luôn gắn lại icon khay hệ thống nhưng **không** tháo/dựng lại GPU nếu cửa sổ nền vẫn gắn hợp lệ vào cùng `Progman`/`SHELLDLL_DefView` (`windows_still_attached`).
  - Khi nhận `WM_DISPLAYCHANGE`, bỏ qua dựng lại bề mặt nếu bố cục màn hình (`monitor_rects`) không đổi; nếu chưa có bề mặt (sau 10 lần lỗi khởi động), vẫn reset `failures`/`retry_at` và gọi `sync_state()` để tự phục hồi.
  - Trong `find_target()`, luôn gửi `0x052C` đúng 1 lần cho mỗi `Progman` mới và chỉ bỏ qua khi **chính `Progman` đó** đã tách lớp trước đó (`LAST_SPLIT_PROGMAN`) và cả `SHELLDLL_DefView` lẫn `WorkerW` vẫn còn (Win11 24H2+); reset cache bằng `reset_split_cache()` khi Explorer khởi động lại.
  - Backoff khởi động nhanh hơn khi Explorer chưa sẵn sàng: `250ms → 500ms → 1s → 3s` (`retry_delay_ms`).
- **Giữ playhead không giật khi đổi cài đặt lúc đang phát** (`rwp-player/src/app.rs`, `pacing.rs`): thêm `reschedule_clock()` trong `UpdateSettings` khi trạng thái không đổi và `!sync_changed`, tránh gọi `reanchor(now)` làm video nhảy về frame 0.
- **Xóa hình nền đang chạy sau khi đổi bằng phím tắt & giữ `.jpg` khi xóa lỗi** (`rwp-studio/src/worker.rs`, `app.rs`): `worker::delete_one` đọc `AppSettings::load()` và trạng thái trực tiếp từ daemon (`get_status().wallpaper`), so sánh đường dẫn bằng `same_path` (bỏ tiền tố `\\?\` và không phân biệt hoa/thường trên Windows), chỉ xóa `.jpg` sau khi `remove_with_retry(path)` thành công.
- **An toàn Media Foundation frame-rate** (`rwp-compiler/src/mf_h264.rs`): `resolve_frame_rate()` fallback về `30/1` khi `MF_MT_FRAME_RATE` thiếu hoặc không hợp lệ (`0/0`, `0/1`, `< 1 fps`), kiểm tra `MF_SOURCE_READERF_ERROR` trong vòng lặp `ReadSample`, và clamp `(ts - base).max(0)`.
- **Tự cập nhật từ fork** (`rwp-studio/src/online.rs`, `online_linux.rs`): hằng `LATEST` (và URL mở release trên Linux) trỏ về `thahnpahm/sky-wallpaper`. Giữ nguyên `SAMPLES` và `fetch_downloads` ở `HordSky/sky-wallpaper` để vẫn tải được kho video mẫu cộng đồng.
- **Tự động cập nhật ngầm (`--auto-update` / `/BG`)** (`rwp-studio/src/main.rs`, `online.rs`, `sys.rs`, `installer/sky-wallpaper.nsi`): `rwp-studio.exe --auto-update` kiểm tra bản mới từ fork mà không tăng RAM cho `rwp-player`; bỏ qua nếu tắt `check_updates`, Studio đang mở (`studio_running`) hoặc đang có app/game fullscreen; xác minh SHA-256, dọn file `.exe` cũ trong `update/` rồi chạy bộ cài `/S /BG` (cờ `/BG` chỉ mở lại `rwp-player.exe`, không bật cửa sổ Studio).

## Quy tắc

- Không cài đè lên bản đang dùng (`%LOCALAPPDATA%\Programs\Sky Wallpaper`), không tắt `rwp-player.exe` đang chạy, không sửa `%LOCALAPPDATA%\RustWallpaper` khi chưa được người dùng đồng ý.
- Repo này **public**: không ghi thông tin cá nhân, tên công ty, đường dẫn riêng của máy vào mã, tài liệu, bài kiểm tra hay commit. Email commit dùng địa chỉ `users.noreply.github.com` đã đặt sẵn trong repo.
- Khi ghép bản mới từ `upstream`, giữ `LATEST` trong `online.rs` và `online_linux.rs` (cùng URL mở release trong `online_linux.rs`) trỏ về `thahnpahm/sky-wallpaper` để nút cập nhật trong app không ghi đè mất các bản sửa riêng.
- Giữ nguyên file `LICENSE` ở thư mục gốc (có điều khoản ghi công `HordSky` kèm link repo gốc).
- `origin` là bản fork, `upstream` là repo gốc, chỉ để lấy bản mới. Chỉ push hoặc phát hành khi người dùng yêu cầu. Không mở issue, Pull Request hay bình luận lên repo gốc khi chưa được yêu cầu; mọi lệnh `gh` ghi dữ liệu phải kèm `-R thahnpahm/sky-wallpaper`.
- Mỗi AI (Claude Code, Antigravity) làm trong một bản sao git riêng, không sửa thẳng ở đây: chạy `node ../../.agents/hooks/ban-sao.mjs tao "sky-wallpaper" <tên-việc> <claude|agy>`, sửa trong folder lệnh in ra, commit từng file theo tên, rồi chạy lệnh `gop` nó in ra. Commit và gộp trên máy theo cách này thì không cần hỏi.
- `tao` báo dự án còn sửa dở thì sửa ngay ở đây và không commit khi chưa được yêu cầu. Thay đổi không phải của mình thì để nguyên. Bị báo file đang có phiên khác sửa thì làm phần khác hoặc báo người dùng, không tự mở khóa.
- Không sửa thứ người dùng không yêu cầu. Họ chỉ hỏi hoặc nhờ kiểm tra thì trả lời, không tự sửa.
- File có đuôi `-thahn` là bản xung đột do OneDrive tạo: không sửa nhầm vào đó, không commit; thấy bản mới thì báo người dùng.

**Lấy bản mới của repo gốc** (khi được yêu cầu): `git fetch upstream tag vX.Y.Z --no-tags`, tạo bản sao bằng `ban-sao.mjs`, `git merge vX.Y.Z` trong bản sao, xử lý trùng nhau (giữ đủ các mục "Đã sửa so với bản gốc"), kiểm tra đạt hết rồi chờ người dùng duyệt trước khi `gop`.

**Phát hành bản mới** (chỉ khi người dùng yêu cầu):

1. Số phiên bản dùng 3 phần (tương thích `parse_ver` trong `online.rs`): phần cuối của bản gốc nhân 100 rồi cộng dần — vd. gốc `1.2.7` thì `1.2.701`, `1.2.702`; gốc `1.2.8` thì `1.2.801`. Phải lớn hơn bản trước.
2. Cập nhật số phiên bản ở `rust-wallpaper/Cargo.toml`, `rust-wallpaper/crates/rwp-player/app.rc`, `rwp-studio/app.rc`, `rwp-switcher/app.rc`, `rust-wallpaper/installer/sky-wallpaper.nsi`, và sửa số phiên bản gốc ở đoạn mở đầu file `AGENTS.md` này. Chạy `cargo check` để `Cargo.lock` theo.
3. Chạy `cargo test --workspace --locked` đạt hết, build `--release` cho 3 crate (`rwp-studio`, `rwp-player`, `rwp-switcher`), đóng gói `SkyWallpaper-x.y.z-setup.exe` bằng NSIS và tính SHA-256.
4. `gop` vào `main`, `git push origin main`, `git tag vx.y.z`, `git push origin vx.y.z`, rồi `gh release create vx.y.z <SkyWallpaper-x.y.z-setup.exe> -R thahnpahm/sky-wallpaper --title "Sky Wallpaper x.y.z" --notes-file <ghi-chu>`. Tên file asset phải khớp mẫu `SkyWallpaper-<ver>-setup.exe` để chức năng tự cập nhật trong `online.rs` nhận ra (GitHub tự gắn digest SHA-256).

## Xong việc

1. `cargo test --workspace --locked` đạt hết, không phát sinh warning biên dịch mới ở file vừa sửa.
2. Đổi phần phát nền hoặc chuyển đổi video thì build `--release` và nói rõ đã test trực tiếp hay chưa.
3. Đổi cách xử lý so với bản gốc thì cập nhật mục "Đã sửa so với bản gốc" ở trên.
