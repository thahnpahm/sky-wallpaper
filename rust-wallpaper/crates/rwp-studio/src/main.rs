//! rwp-studio: Sky Wallpaper Studio GUI (egui/eframe).
//! Closing the window exits the Studio process completely (0 MB RAM); rwp-player stays in background.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
#[cfg_attr(not(windows), path = "online_linux.rs")]
mod online;
#[cfg_attr(not(windows), path = "sys_linux.rs")]
mod sys;
mod worker;

fn run_auto_update() {
    if !rwp_common::AppSettings::load().check_updates {
        return;
    }
    if sys::studio_running() {
        return;
    }
    if matches!(
        worker::get_status(),
        Ok(s) if s.state == rwp_common::PlayerState::HardPause(rwp_common::PauseReason::Fullscreen)
    ) {
        return;
    }
    match online::auto_update_silent() {
        Ok(Some(v)) => {
            sys::log_studio(&format!("auto-update: đã tải và khởi chạy cài ngầm v{v}"));
        }
        Ok(None) => {}
        Err(e) => {
            sys::log_studio(&format!("auto-update lỗi: {e}"));
        }
    }
}

fn main() {
    if std::env::args().any(|a| a == "--auto-update") {
        run_auto_update();
        return;
    }
    if !sys::acquire_single_instance() {
        return;
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(sys::WINDOW_TITLE)
            .with_icon(eframe::egui::IconData { rgba: include_bytes!("../icon.rgba").to_vec(), width: 256, height: 256 })
            .with_inner_size([860.0, 640.0])
            .with_min_inner_size([680.0, 560.0])
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        sys::WINDOW_TITLE,
        options,
        Box::new(|cc| Ok(Box::new(app::StudioApp::new(cc)))),
    ) {
        // GUI (OpenGL/eframe) không khởi tạo được: ghi studio.log + hiện hộp thoại dễ hiểu
        // thay vì chỉ có biểu tượng trên khay mà không có cửa sổ (GPU cũ / driver Basic Display).
        let log_path = sys::log_studio(&format!("Không khởi tạo được cửa sổ Studio: {e}"));
        sys::show_error_box(&format!(
            "Sky Wallpaper Studio không mở được giao diện.\n\n\
             Chi tiết: {e}\n\n\
             Nguyên nhân thường gặp: driver đồ họa quá cũ, hoặc máy đang dùng Microsoft Basic Display Adapter \
             (chỉ có OpenGL 1.1) nên không đủ cho giao diện OpenGL của Studio.\n\
             Hãy cài driver GPU mới nhất từ trang của Intel / AMD / NVIDIA rồi thử lại.\n\n\
             Nhật ký chi tiết đã ghi vào:\n{log_path}"
        ));
    }
    std::process::exit(0);
}
