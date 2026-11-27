#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

use chrono::Local;
use std::time::Duration;

fn current_time() -> slint::SharedString {
	Local::now().format("%H:%M:%S").to_string().into()
}

#[cfg(windows)]
fn hide_from_alt_tab(window: &ClockWindow) {
	use raw_window_handle_06::{HasWindowHandle, RawWindowHandle};
	use windows::Win32::Foundation::HWND;
	use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowLongPtrW, SetWindowPos, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};

	let window_handle = window.window().window_handle();
	let Ok(handle) = HasWindowHandle::window_handle(&window_handle) else {
		return;
	};
	let RawWindowHandle::Win32(win32_handle) = handle.as_raw() else {
		return;
	};

	let hwnd = HWND(win32_handle.hwnd.get() as *mut std::ffi::c_void);
	if hwnd.0.is_null() {
		return;
	}
	let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
	let style = (style & !(WS_EX_APPWINDOW.0 as isize)) | WS_EX_TOOLWINDOW.0 as isize;
	unsafe {
		SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
		let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
	}
}

fn main() -> Result<(), slint::PlatformError> {
	let window = ClockWindow::new()?;
	window.set_time(current_time());
	window.show()?;

	#[cfg(windows)]
	let _style_timer = {
		hide_from_alt_tab(&window);

		let weak_window = window.as_weak();
		let style_timer = slint::Timer::default();
		style_timer.start(slint::TimerMode::SingleShot, Duration::from_millis(100), move || {
			let Some(window) = weak_window.upgrade() else {
				return;
			};
			hide_from_alt_tab(&window);
		});
		style_timer
	};

	let weak_window = window.as_weak();
	let timer = slint::Timer::default();
	timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
		if let Some(window) = weak_window.upgrade() {
			window.set_time(current_time());
		}
	});

	window.run()
}
