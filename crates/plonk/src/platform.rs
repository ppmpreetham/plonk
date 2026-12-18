#[cfg(target_os = "windows")]
use gpui::{
    App, AppContext, Empty, WindowBounds, WindowKind, WindowOptions, bounds, point, px, size,
};
use gpui::{Pixels, Size, Window};
#[cfg(target_os = "windows")]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
#[cfg(target_os = "windows")]
use winsafe::{
    EnumThreadWindows, GetCurrentProcessId, GetCurrentThreadId, HRGN, HWND, RECT, SysResult,
};

pub const RESIZES: bool = cfg!(not(target_os = "windows"));

#[cfg(target_os = "windows")]
fn cut(hwnd: &HWND, (width, height): (i32, i32)) -> SysResult<()> {
    let (outer, inner) = (hwnd.GetWindowRect()?, hwnd.GetClientRect()?);
    let frame = (outer.right - outer.left - inner.right) / 2;
    let left = frame + (inner.right - width) / 2;
    let mut region = HRGN::CreateRectRgn(RECT {
        left,
        top: 0,
        right: left + width,
        bottom: height,
    })?;
    hwnd.SetWindowRgn(&region.leak(), true)
}

#[cfg(target_os = "windows")]
pub fn fit(window: &mut Window, area: Size<Pixels>) {
    let scale = window.scale_factor();
    let [width, height] =
        [area.width, area.height].map(|side| (f32::from(side) * scale).ceil() as i32);
    let own = match window.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get(),
        _ => return,
    };
    let _ = EnumThreadWindows(GetCurrentThreadId(), |hwnd| {
        if hwnd.ptr().addr().cast_signed() == own {
            let _ = cut(&hwnd, (width, height));
        }
        true
    });
}

#[cfg(not(target_os = "windows"))]
pub fn fit(window: &mut Window, area: Size<Pixels>) {
    window.resize(area);
}

#[cfg(target_os = "windows")]
pub fn wake_frames(cx: &mut App) {
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(
                point(px(0.0), px(0.0)),
                size(px(1.0), px(1.0)),
            ))),
            titlebar: None,
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            ..WindowOptions::default()
        },
        |_, cx| cx.new(|_| Empty),
    );
    cx.spawn(async move |cx| {
        if let Ok(helper) = opened.await {
            let _ = helper.update(cx, |_, window, _| window.remove_window());
        }
    })
    .detach();
}

#[cfg(not(target_os = "windows"))]
pub const fn wake_frames(_cx: &mut gpui::App) {}

#[derive(Default)]
pub struct Front {
    #[cfg(target_os = "windows")]
    window: Option<HWND>,
}

#[cfg(target_os = "windows")]
impl Front {
    pub fn note(&mut self) {
        if let Some(front) = HWND::GetForegroundWindow()
            && front.GetWindowThreadProcessId().1 != GetCurrentProcessId()
        {
            self.window = Some(front);
        }
    }

    pub fn restore(&mut self) {
        if let Some(front) = self.window.take() {
            let _ = front.SetForegroundWindow();
        }
    }
}

#[cfg(not(target_os = "windows"))]
#[expect(
    clippy::unused_self,
    reason = "the same calls as on Windows, where the window in front is remembered"
)]
impl Front {
    pub const fn note(&mut self) {}

    pub const fn restore(&mut self) {}
}
