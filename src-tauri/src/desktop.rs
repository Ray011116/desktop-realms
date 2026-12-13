use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize};
use windows_sys::Win32::{
    Foundation::RECT,
    UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    },
};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub anchor: u32,
    pub monitor: String,
    pub height: u32,
    pub on_top: bool,
    pub low_power: bool,
    pub hide_fullscreen: bool,
    pub light: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            anchor: 320,
            monitor: String::new(),
            height: 16,
            on_top: true,
            low_power: false,
            hide_fullscreen: true,
            light: "auto".into(),
        }
    }
}
impl Preferences {
    pub fn validate(&self) -> Result<(), String> {
        if self.anchor > 640
            || !(8..=28).contains(&self.height)
            || !matches!(self.light.as_str(), "auto" | "day" | "night")
        {
            return Err("未知的山景参数".into());
        }
        Ok(())
    }
}
#[derive(Clone, PartialEq, Serialize, Debug)]
pub struct Display {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}
#[derive(Clone, Default, PartialEq, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub screens: Vec<Display>,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub active_monitor: String,
}
fn strip(x: i32, y: i32, width: u32, height: u32, percent: u32) -> (i32, i32, u32, u32) {
    let h = (height * percent / 100).max(1);
    (x, y + (height - h) as i32, width, h)
}

fn id(m: &Monitor) -> String {
    m.name()
        .cloned()
        .unwrap_or_else(|| format!("{}:{}", m.position().x, m.position().y))
}

fn is_fullscreen(m: &Monitor) -> bool {
    // Inspect only the foreground window's geometry. Ignore Explorer desktop surfaces.
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || IsIconic(h) != 0 {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == std::process::id() {
            return false;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(h, class.as_mut_ptr(), class.len() as i32);
        if matches!(
            String::from_utf16_lossy(&class[..len as usize]).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r) == 0 {
            return false;
        }
        let p = m.position();
        let s = m.size();
        r.left <= p.x
            && r.top <= p.y
            && r.right >= p.x + s.width as i32
            && r.bottom >= p.y + s.height as i32
    }
}

pub fn measure(app: &AppHandle, p: &Preferences) -> Result<Layout, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let primary = app.primary_monitor().map_err(|e| e.to_string())?;
    let m = monitors
        .iter()
        .find(|m| id(m) == p.monitor)
        .or(primary.as_ref())
        .or(monitors.first())
        .ok_or("找不到可用显示器")?;
    let work = m.work_area();
    let (left, top, width, height) = strip(
        work.position.x,
        work.position.y,
        work.size.width,
        work.size.height,
        p.height,
    );
    let screens = monitors
        .iter()
        .map(|d| Display {
            id: id(d),
            width: d.size().width,
            height: d.size().height,
            primary: primary
                .as_ref()
                .is_some_and(|a| a.position() == d.position()),
        })
        .collect();
    Ok(Layout {
        screens,
        left,
        top,
        width,
        height,
        fullscreen: p.hide_fullscreen && is_fullscreen(m),
        active_monitor: id(m),
    })
}

pub fn place(app: &AppHandle, layout: &Layout, show: bool, on_top: bool) -> tauri::Result<()> {
    let w = app.get_webview_window("mountain").unwrap();
    if !show {
        w.hide()?;
    }
    w.set_position(PhysicalPosition::new(layout.left, layout.top))?;
    w.set_size(PhysicalSize::new(layout.width, layout.height))?;
    w.set_always_on_top(on_top)?;
    w.set_ignore_cursor_events(true)?;
    if show && !w.is_visible()? {
        w.show()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn taskbar_and_secondary_monitor() {
        assert_eq!(strip(0, 0, 1920, 1040, 16), (0, 874, 1920, 166));
        assert_eq!(strip(-2560, -200, 2560, 1400, 20), (-2560, 920, 2560, 280));
        assert_eq!(strip(60, 48, 1380, 900, 12), (60, 840, 1380, 108));
    }
    #[test]
    fn validates_settings() {
        assert!(Preferences::default().validate().is_ok());
        let bad = Preferences {
            height: 101,
            ..Default::default()
        };
        assert!(bad.validate().is_err());
    }
}
