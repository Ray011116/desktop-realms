#![cfg_attr(
    not(any(debug_assertions, feature = "smoke")),
    windows_subsystem = "windows"
)]

mod atlas;
#[cfg(test)]
mod atlas_tests;
mod desktop;
mod qinglan;
mod world;
type Save = world::World<atlas::Realm>;
#[cfg(feature = "smoke")]
mod smoke;
mod store;
use desktop::{Layout, Preferences};
use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};

#[derive(Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct View {
    #[serde(skip)]
    world: Save,
    area: usize,
    desktop_area: usize,
    role: String,
    slots: Vec<u32>,
    prefs: Preferences,
    layout: Layout,
    hidden: bool,
    interactive: bool,
    shortcut: String,
    paused: bool,
    panel_open: bool,
    speed: u64,
    away: Option<(u64, u64)>,
    revision: u64,
}
struct State {
    view: View,
    db: rusqlite::Connection,
}
type Shared = Mutex<State>;

fn snapshot(app: AppHandle) -> View {
    app.state::<Shared>().lock().unwrap().view.clone()
}
#[derive(Serialize, Clone)]
struct Projected<'a> {
    #[serde(flatten)]
    view: &'a View,
    world: RegionView<'a>,
    seed: u32,
    map: Vec<&'a atlas::Land>,
    trips: &'a [atlas::Journey],
    notices: &'a std::collections::VecDeque<atlas::Notice>,
    region: usize,
}
#[derive(Serialize, Clone)]
struct RegionView<'a> {
    tick: u64,
    state: &'a qinglan::Qinglan,
}
fn project(v: &View, desktop: bool) -> Projected<'_> {
    let r = &v.world.state;
    let region = if desktop { v.desktop_area } else { v.area };
    Projected {
        view: v,
        world: RegionView {
            tick: v.world.tick,
            state: &r.regions[region],
        },
        seed: r.seed,
        map: r.regions.iter().map(|a| &a.land).collect(),
        trips: &r.trips,
        notices: &r.notices,
        region,
    }
}
#[tauri::command]
fn fetch(app: AppHandle, window: tauri::WebviewWindow) -> Result<serde_json::Value, String> {
    serde_json::to_value(project(&snapshot(app), window.label() == "mountain"))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn realm(
    app: AppHandle,
    window: tauri::WebviewWindow,
    command: String,
    value: u32,
) -> Result<(), String> {
    let mut v = snapshot(app.clone());
    let desktop = window.label() == "mountain";
    if desktop && !v.interactive {
        return Err("桌面穿透中".into());
    }
    let index = if desktop { v.desktop_area } else { v.area };
    let db = app.state::<Shared>();
    match command.as_str() {
        "pin" if !desktop => v.desktop_area = v.area,
        "visit" if (value as usize) < v.world.state.regions.len() => {
            if desktop {
                v.desktop_area = value as usize
            } else {
                v.area = value as usize
            }
        }
        "观察" | "掌门" | "天道" => v.role = command,
        "switch" | "create" if !desktop => {
            let guard = db.lock().unwrap();
            store::save_world(&guard.db, &v.world)?;
            if command == "create" {
                if v.slots.contains(&value) {
                    return Err("这个种子已经有存档，直接切换即可".into());
                }
                v.world = Save {
                    state: atlas::Realm::generate(value, None),
                    ..Save::default()
                };
            } else {
                v.world = store::load_seed(&guard.db, value)?;
            }
            store::save_world(&guard.db, &v.world)?;
            v.slots = store::slots(&guard.db)?;
            v.role = "观察".into();
            v.area = 0;
            v.desktop_area = 0;
            v.away = None;
            v.speed = 1;
        }
        _ => {
            if value as usize != index {
                return Err("地点已经切换，请重新选择".into());
            }
            let permitted = match v.role.as_str() {
                "掌门" => {
                    matches!(command.as_str(), "放养" | "传功" | "护田" | "扩建" | "招徒")
                        && matches!(index, 0 | 1)
                }
                "天道" => matches!(command.as_str(), "降雨" | "点化" | "造物" | "造境"),
                _ => false,
            };
            if !permitted {
                return Err("当前身份不能在此处执行此操作".into());
            }
            let tick = v.world.tick;
            let msg = v.world.state.regions[index].govern(tick, &command)?;
            v.world.state.note(tick, index, msg);
            store::save_world(&db.lock().unwrap().db, &v.world)?;
        }
    }
    change(&app, v, false)
}

// These changes run on the window event loop. Never hold the state lock across a window call.
fn change(app: &AppHandle, mut next: View, force: bool) -> Result<(), String> {
    let old = snapshot(app.clone());
    if force
        || old.prefs != next.prefs
        || next.world.tick == old.world.tick
        || next.world.tick.is_multiple_of(next.speed)
    {
        next.layout = desktop::measure(app, &next.prefs)?;
    }
    if next == old && !force {
        return Ok(());
    }
    let apply = |v: &View| {
        desktop::place(
            app,
            &v.layout,
            !v.hidden && !v.layout.fullscreen,
            v.prefs.on_top,
            v.interactive,
        )
    };
    if force
        || next.layout != old.layout
        || next.hidden != old.hidden
        || next.interactive != old.interactive
        || next.prefs.on_top != old.prefs.on_top
    {
        apply(&next).map_err(|e| e.to_string())?;
    }
    let state = app.state::<Shared>();
    if old.prefs != next.prefs {
        let result = store::save(&state.lock().unwrap().db, &next.prefs);
        if let Err(e) = result {
            let _ = apply(&old);
            return Err(e);
        }
    }
    if old.world.tick != next.world.tick && next.world.tick.is_multiple_of(30) {
        let result = store::save_world(&state.lock().unwrap().db, &next.world);
        if let Err(e) = result {
            report(app, Err(e))
        }
    }
    next.revision += 1;
    state.lock().unwrap().view = next.clone();
    if next.panel_open {
        app.emit_to("panel", "scene", project(&next, false))
            .map_err(|e| e.to_string())?;
    }
    if !next.interactive {
        next.world.state.trim(next.desktop_area, false);
    }
    app.emit_to("mountain", "scene", project(&next, true))
        .map_err(|e| e.to_string())
}

fn panel(app: &AppHandle, open: bool) -> Result<(), String> {
    let Some(w) = app.get_webview_window("panel") else {
        if open {
            rebuild_panel(app.clone());
        }
        return Ok(());
    };
    let mut v = snapshot(app.clone());
    if !open && v.panel_open {
        v.away = Some((v.world.tick, v.world.tick));
    } else if open && !v.panel_open {
        v.away = v.away.map(|(from, _)| (from, v.world.tick));
    }
    v.panel_open = open;
    if open {
        if w.current_monitor().ok().flatten().is_none() {
            w.center().map_err(|e| e.to_string())?
        }
        w.show().map_err(|e| e.to_string())?;
        w.unminimize().map_err(|e| e.to_string())?;
        w.set_focus().map_err(|e| e.to_string())?;
    } else {
        w.destroy().map_err(|e| e.to_string())?;
    }
    change(app, v, false)
}

// WebView2 creation may block if requested synchronously inside a Windows event callback.
fn rebuild_panel(app: AppHandle) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static BUILDING: AtomicBool = AtomicBool::new(false);
    if BUILDING.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        let config = app
            .config()
            .app
            .windows
            .iter()
            .find(|c| c.label == "panel")
            .unwrap();
        let built = tauri::WebviewWindowBuilder::from_config(&app, config).and_then(|b| b.build());
        BUILDING.store(false, Ordering::Release);
        match built {
            Ok(_) => {
                let h = app.clone();
                let _ = app.run_on_main_thread(move || report(&h, panel(&h, true)));
            }
            Err(e) => report(&app, Err(e.to_string())),
        }
    });
}

fn action(app: &AppHandle, id: &str) -> Result<(), String> {
    let mut v = snapshot(app.clone());
    match id {
        "show" => return panel(app, true),
        "close" => return panel(app, false),
        "toggle" => {
            v.hidden = !v.hidden;
            v.interactive = false
        }
        "interact" => {
            v.interactive = !v.interactive;
            v.hidden = false;
        }
        "pause" => v.paused = !v.paused,
        "normal" => v.speed = 1,
        "fast" => v.speed = 5,
        "rapid" => v.speed = 10,
        "power" => v.prefs.low_power = !v.prefs.low_power,
        "reset" => {
            v.role = "观察".into();
            v.area = 0;
            v.desktop_area = 0;
            v.hidden = false;
            v.interactive = false;
            v.paused = false;
            v.speed = 1;
            v.prefs = Preferences::default();
            if let Some(w) = app.get_webview_window("panel") {
                w.center().map_err(|e| e.to_string())?;
            }
            change(app, v, true)?;
            return panel(app, true);
        }
        "exit" => {
            store::save_world(&app.state::<Shared>().lock().unwrap().db, &v.world)?;
            for w in app.webview_windows().values() {
                w.destroy().map_err(|e| e.to_string())?;
            }
            return Ok(());
        }
        _ => return Err("未知操作".into()),
    }
    change(app, v, false)
}

#[tauri::command]
fn control(
    app: AppHandle,
    window: tauri::WebviewWindow,
    id: String,
    prefs: Option<Preferences>,
) -> Result<(), String> {
    if window.label() != "panel"
        && !(snapshot(app.clone()).interactive
            && matches!(
                id.as_str(),
                "interact" | "show" | "pause" | "normal" | "fast" | "rapid"
            ))
    {
        return Err("请从面板设置".into());
    }
    if id == "save" {
        let p = prefs.ok_or("缺少山景参数")?;
        p.validate()?;
        let mut v = snapshot(app.clone());
        v.prefs = p;
        change(&app, v, false)
    } else {
        action(&app, &id)
    }
}

fn report(app: &AppHandle, result: Result<(), String>) {
    if let Err(e) = result {
        eprintln!("{e}");
        let _ = app.emit("scene-error", e);
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, name: &str| MenuItem::with_id(app, id, name, true, None::<&str>);
    let show = item("show", "打开桌上仙山")?;
    let toggle = item("toggle", "显示 / 隐藏仙山")?;
    let interact = item("interact", "切换桌面交互 / 穿透")?;
    let pause = item("pause", "暂停 / 继续仙山")?;
    let power = item("power", "切换省电模式")?;
    let reset = item("reset", "找回仙山并恢复默认")?;
    let sep = PredefinedMenuItem::separator(app)?;
    let exit = item("exit", "退出桌上仙山")?;
    let menu = Menu::with_items(
        app,
        &[
            &show, &interact, &toggle, &pause, &power, &reset, &sep, &exit,
        ],
    )?;
    TrayIconBuilder::with_id("peaks")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("桌上仙山 · 左键打开，右键菜单")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|a, e| report(a, action(a, e.id.as_ref())))
        .on_tray_icon_event(|t, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                let a = t.app_handle();
                report(a, panel(a, true))
            }
        })
        .build(app)?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let a = app.clone();
            let _ = app.run_on_main_thread(move || {
                if a.try_state::<Shared>().is_some() {
                    report(&a, panel(&a, true));
                }
            });
        }))
        .invoke_handler(tauri::generate_handler![fetch, control, realm])
        .setup(|app| {
            #[cfg(not(feature = "smoke"))]
            let (db, prefs) = {
                let path = app.path().app_local_data_dir()?;
                std::fs::create_dir_all(&path)?;
                store::open(&path.join("peaks.sqlite3"))?
            };
            #[cfg(feature = "smoke")]
            let (db, prefs) = store::open(std::path::Path::new(":memory:"))?;
            let world = store::read_world(&db)?;
            store::save_world(&db, &world)?;
            let view = View {
                world,
                area: 0,
                desktop_area: 0,
                role: "观察".into(),
                slots: store::slots(&db)?,
                prefs,
                layout: Layout::default(),
                hidden: false,
                interactive: false,
                shortcut: desktop::shortcut(app.handle().clone()),
                paused: false,
                panel_open: true,
                speed: 1,
                away: None,
                revision: 0,
            };
            app.manage(Mutex::new(State {
                view: view.clone(),
                db,
            }));
            let a = app.handle();
            // A fast WebView can request a snapshot while the other is still being built.
            // Register the save before starting either WebView.
            for cfg in &a.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(a, cfg)?.build()?;
            }
            tray(a)?;
            change(a, view, true)?;
            a.get_webview_window("panel").unwrap().show()?;
            #[cfg(feature = "smoke")]
            smoke::start(a.clone());
            let handle = a.clone();
            std::thread::spawn(move || loop {
                let delay = {
                    let state = handle.state::<Shared>();
                    let guard = state.lock().unwrap();
                    if guard.view.paused {
                        1000
                    } else {
                        1000 / guard.view.speed
                    }
                };
                std::thread::sleep(Duration::from_millis(delay));
                let h = handle.clone();
                if handle
                    .run_on_main_thread(move || {
                        let mut v = snapshot(h.clone());
                        if !v.paused {
                            v.world.advance();
                        }
                        report(&h, change(&h, v, false))
                    })
                    .is_err()
                {
                    break;
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep the controls readable above the ridge on smaller monitors.
            if let WindowEvent::Focused(focused) = event {
                if window.label() == "panel" {
                    let _ = window.set_always_on_top(*focused);
                }
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let a = window.app_handle();
                if window.label() == "panel" {
                    report(a, panel(a, false))
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("无法启动桌上仙山");
}
