use std::time::Duration;

#[cfg(target_os = "windows")]
use winapi::{
    shared::windef::HWND,
    um::winuser::{KillTimer, PostMessageW, SetTimer, USER_TIMER_MAXIMUM, WM_PAINT},
};

#[cfg(target_os = "windows")]
#[derive(Clone)]
pub struct Wake(isize);

#[cfg(target_os = "windows")]
impl Wake {
    // 使用本窗口独立的计时器 ID，不在回调中持有应用指针。
    const TIMER_ID: usize = 0x5252;

    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, raw_window_handle::HandleError> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match cc.window_handle()?.as_raw() {
            RawWindowHandle::Win32(handle) => Ok(Self(handle.hwnd.get())),
            _ => Err(raw_window_handle::HandleError::NotSupported),
        }
    }

    pub fn notify(&self) {
        // 隐藏的窗口不会响应 winit 的 RDW_INTERNALPAINT。投递消息，
        // 让 winit 在自己的事件循环里处理重绘，不跨线程修改窗口样式。
        unsafe {
            PostMessageW(self.0 as HWND, WM_PAINT, 0, 0);
        }
    }

    pub fn schedule(&self, delay: Duration) -> bool {
        unsafe extern "system" fn on_timeout(hwnd: HWND, _: u32, id: usize, _: u32) {
            KillTimer(hwnd, id);
            Wake(hwnd as isize).notify();
        }

        let ms = delay.as_millis().min(USER_TIMER_MAXIMUM as u128) as u32;
        // 同一 HWND 和 ID 上重复设置会替换旧计时器，销毁窗口时系统会清理它。
        unsafe { SetTimer(self.0 as HWND, Self::TIMER_ID, ms, Some(on_timeout)) != 0 }
    }

    pub fn cancel(&self) {
        unsafe {
            KillTimer(self.0 as HWND, Self::TIMER_ID);
        }
    }
}

#[cfg(not(target_os = "windows"))]
#[derive(Clone)]
pub struct Wake(eframe::egui::Context);

#[cfg(not(target_os = "windows"))]
impl Wake {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, std::convert::Infallible> {
        Ok(Self(cc.egui_ctx.clone()))
    }

    pub fn notify(&self) {
        self.0.request_repaint();
    }

    pub fn schedule(&self, delay: Duration) -> bool {
        self.0.request_repaint_after(delay);
        true
    }

    pub fn cancel(&self) {}
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::Wake;
    use std::ptr::null_mut;
    use std::time::{Duration, Instant};
    use winapi::um::winuser::*;

    #[test]
    fn hidden_window_gets_tray_and_deadline_wakeups() {
        // 仅为测试创建一个不可见的系统窗口，不启动主界面或托盘。
        let class: Vec<_> = "STATIC\0".encode_utf16().collect();
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                300,
                400,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            assert!(!hwnd.is_null());
            let wake = Wake(hwnd as isize);
            let mut msg = std::mem::zeroed();
            wake.notify();
            let immediate = PeekMessageW(&mut msg, hwnd, WM_PAINT, WM_PAINT, PM_REMOVE) != 0;
            let armed = wake.schedule(Duration::from_millis(20));
            let limit = Instant::now() + Duration::from_secs(2);
            let mut fired = false;
            while Instant::now() < limit {
                if PeekMessageW(&mut msg, hwnd, WM_TIMER, WM_TIMER, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                    fired = PeekMessageW(&mut msg, hwnd, WM_PAINT, WM_PAINT, PM_REMOVE) != 0;
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            DestroyWindow(hwnd);
            assert!(immediate, "托盘事件未唤醒隐藏窗口");
            assert!(armed && fired, "到期未唤醒隐藏窗口");
        }
    }
}
