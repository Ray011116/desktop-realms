#![cfg_attr(
    not(any(debug_assertions, feature = "smoke")),
    windows_subsystem = "windows"
)]

mod atlas;
#[cfg(test)]
mod atlas_tests;
mod checkpoint;
mod desktop;
mod guild;
mod library;
mod qinglan;
#[cfg(test)]
mod release_tests;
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
    air: qinglan::air::Air,
    #[serde(skip)]
    world: Save,
    #[serde(skip)]
    points: Vec<checkpoint::Point>,
    area: usize,
    desktop_area: usize,
    role: String,
    school: Option<usize>,
    #[serde(skip)]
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
    stars: rusqlite::Connection,
}
impl State {
    fn active(&self) -> &rusqlite::Connection {
        if self.view.world.state.fantasy() {
            &self.stars
        } else {
            &self.db
        }
    }
}
type Shared = Mutex<State>;

fn snapshot(app: AppHandle) -> View {
    app.state::<Shared>().lock().unwrap().view.clone()
}
#[derive(Serialize, Clone)]
struct Projected<'a> {
    leagues: Vec<(Option<usize>, u32)>,
    closeup: Option<&'a qinglan::air::Closeup>,
    slots: &'a [u32],
    #[serde(rename = "tourSite")]
    tour_site: Option<usize>,
    bulletin: Option<&'a qinglan::air::Bulletin>,
    fantasy: bool,
    quest: Option<&'static str>,
    links: Vec<WatchLink<'a>>,
    points: &'a [checkpoint::Point],
    #[serde(flatten)]
    view: &'a View,
    world: RegionView<'a>,
    seed: u32,
    map: Vec<&'a atlas::Land>,
    accords: Vec<&'a qinglan::accord::Accord>,
    trips: &'a [atlas::Journey],
    notices: Option<&'a std::collections::VecDeque<atlas::Notice>>,
    history: Option<&'a std::collections::VecDeque<atlas::Notice>>,
    ranks: Option<RankTable>,
    region: usize,
    watches: &'a [qinglan::chronicle::Watch],
    watching: Vec<u32>,
}
#[derive(Serialize, Clone)]
struct WatchLink<'a> {
    region: usize,
    uid: u32,
    name: &'a str,
}
#[derive(Serialize, Clone)]
struct RegionView<'a> {
    tick: u64,
    state: DisplayRegion<'a>,
}
#[derive(Serialize, Clone)]
#[serde(untagged)]
enum DisplayRegion<'a> {
    Full(&'a qinglan::Qinglan),
    Quiet(qinglan::Scenery<'a>),
}
#[derive(Serialize, Clone)]
struct RankTable {
    names: [&'static str; 8],
    need: [u32; 8],
    years: [u32; 8],
    span: [u32; 8],
    cost: [u64; 8],
}
fn project(v: &View, desktop: bool) -> Projected<'_> {
    let r = &v.world.state;
    let region = if desktop { v.desktop_area } else { v.area };
    use qinglan::cultivation::*;
    let brief = desktop && !v.interactive;
    Projected {
        leagues: if desktop {
            vec![]
        } else {
            r.regions
                .iter()
                .map(|r| (r.banner.leader, r.banner.power))
                .collect()
        },
        closeup: if desktop && v.prefs.tour && v.prefs.highlights {
            v.air.closeup.as_ref()
        } else {
            None
        },
        slots: if desktop { &[] } else { &v.slots },
        tour_site: if desktop && v.prefs.tour {
            v.air.site(&v.world, region)
        } else {
            None
        },
        bulletin: if desktop && v.prefs.broadcast {
            v.air.story.as_ref()
        } else {
            None
        },
        fantasy: r.fantasy(),
        quest: r.regions[region]
            .guild
            .as_ref()
            .map(|g| guild::QUESTS[g.quest].0),
        links: if desktop && v.interactive {
            r.watches
                .iter()
                .filter(|w| w.end.is_none())
                .map(|w| WatchLink {
                    region: w.region,
                    uid: w.uid,
                    name: &w.name,
                })
                .collect()
        } else {
            vec![]
        },
        points: if desktop { &[] } else { &v.points },
        view: v,
        watches: if desktop { &[] } else { &r.watches },
        watching: if brief {
            vec![]
        } else {
            r.watches
                .iter()
                .filter(|w| w.region == region)
                .map(|w| w.uid)
                .collect()
        },
        world: RegionView {
            tick: v.world.tick,
            state: if brief {
                DisplayRegion::Quiet(r.regions[region].quiet())
            } else {
                DisplayRegion::Full(&r.regions[region])
            },
        },
        seed: r.seed,
        accords: if desktop {
            vec![]
        } else {
            r.accords
                .iter()
                .filter(|a| a.a == region || a.b == region)
                .collect()
        },
        map: if brief {
            vec![]
        } else {
            r.regions.iter().map(|a| &a.land).collect()
        },
        trips: if brief { &[] } else { &r.trips },
        notices: (!brief).then_some(&r.notices),
        history: (!desktop).then_some(&r.history),
        ranks: (!desktop && !r.fantasy()).then_some(RankTable {
            names: RANKS,
            need: NEED,
            years: YEARS,
            span: SPAN,
            cost: COST,
        }),
        region,
    }
}
#[tauri::command]
fn archive(
    app: AppHandle,
    window: tauri::WebviewWindow,
    seed: u32,
    fantasy: bool,
    region: usize,
) -> Result<qinglan::annals::Archive, String> {
    let shared = app.state::<Shared>();
    let state = shared.lock().unwrap();
    let world = &state.view.world.state;
    if window.label() != "panel" || world.seed != seed || world.fantasy() != fantasy {
        return Err("当前世界已改变".into());
    }
    world.archive(region).ok_or_else(|| "地界已改变".into())
}
#[tauri::command]
fn fetch(app: AppHandle, window: tauri::WebviewWindow) -> Result<serde_json::Value, String> {
    serde_json::to_value(project(&snapshot(app), window.label() == "mountain"))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn manage(
    app: AppHandle,
    window: tauri::WebviewWindow,
    seed: u32,
    fantasy: bool,
    operation: String,
    seeds: Vec<u32>,
) -> Result<Vec<library::Record>, String> {
    let shared = app.state::<Shared>();
    let mut state = shared.lock().unwrap();
    if window.label() != "panel"
        || state.view.world.state.seed != seed
        || state.view.world.state.fantasy() != fantasy
    {
        return Err("世界已切换，请重新打开世界管理".into());
    }
    let list = library::manage(state.active(), seed, &operation, &seeds)?;
    if operation != "list" {
        state.view.slots = store::slots(state.active())?;
        state.view.revision += 1;
        let payload =
            serde_json::to_string(&project(&state.view, false)).map_err(|e| e.to_string())?;
        drop(state);
        app.emit_str_to("panel", "scene", payload)
            .map_err(|e| e.to_string())?;
    }
    Ok(list)
}
#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn realm(
    app: AppHandle,
    window: tauri::WebviewWindow,
    command: String,
    value: u32,
    target: Option<u32>,
    seed: u32,
    era: u32,
    fantasy: bool,
) -> Result<(), String> {
    let mut v = snapshot(app.clone());
    let desktop = window.label() == "mountain";
    if desktop && !v.interactive {
        return Err("桌面穿透中".into());
    }
    let index = if desktop { v.desktop_area } else { v.area };
    if v.world.state.fantasy() != fantasy
        || v.world.state.seed != seed
        || v.world.state.regions[index].land.era != era
    {
        return Err("世界或地界已变，请重新选择".into());
    }
    let db = app.state::<Shared>();
    let reset_air = matches!(
        command.as_str(),
        "switch" | "create" | "restore" | "years" | "theme"
    );
    match command.as_str() {
        "theme" if value <= 1 => {
            let next = value == 1;
            if next == fantasy {
                return Ok(());
            }
            let guard = db.lock().unwrap();
            store::save_world(guard.active(), &v.world)?;
            let other = if next { &guard.stars } else { &guard.db };
            v.world = store::resume(other, next, seed).map_err(|e| e.to_string())?;
            store::save_world(other, &v.world)?;
            v.slots = store::slots(other)?;
            v.points = checkpoint::list(other, v.world.state.seed)?;
            v.area = 0;
            v.desktop_area = 0;
            v.away = None;
            v.speed = 1;
            v.role = "观察".into();
            v.school = None;
            store::select(&guard.db, next)?;
        }
        "watch" => {
            let area = value as usize;
            let uid = target.ok_or("请选择门人")?;
            if area != index
                && (desktop
                    || !v
                        .world
                        .state
                        .watches
                        .iter()
                        .any(|w| w.region == area && w.uid == uid))
            {
                return Err("目标地区已改变".into());
            }
            v.world.state.watch(area, uid, v.world.tick)?;
            store::save_world(db.lock().unwrap().active(), &v.world)?;
        }
        "pin" if !desktop && value <= 640 => {
            v.desktop_area = v.area;
            v.prefs.anchor = value;
            v.prefs.tour = false;
        }
        "visit" if (value as usize) < v.world.state.regions.len() => {
            if desktop {
                v.prefs.tour = false;
                v.desktop_area = value as usize
            } else {
                v.area = value as usize
            }
        }
        "观察" | "掌门" | "天道" if !fantasy => {
            if value as usize != index {
                return Err("地区已切换".into());
            }
            v.school = if command == "掌门" {
                Some(
                    v.world.state.regions[index]
                        .land
                        .owner
                        .ok_or("请先前往要执掌的宗门或分峰")?,
                )
            } else {
                None
            };
            v.role = command;
        }
        "观察" | "会长" | "造物主" if fantasy && value as usize == index => {
            v.school = (command == "会长").then_some(index);
            v.role = command;
        }
        "keep" if !desktop => {
            v.points = checkpoint::keep(db.lock().unwrap().active(), &v.world, "手动")?;
        }
        "restore" if !desktop => {
            (v.world, v.points) =
                checkpoint::restore(db.lock().unwrap().active(), &v.world, value)?;
            v.role = "观察".into();
            v.school = None;
            v.area = 0;
            v.desktop_area = 0;
            v.away = None;
            v.paused = true;
            v.speed = 1;
        }
        "years" if !desktop && matches!(value, 10 | 100) => {
            v.points = checkpoint::keep(db.lock().unwrap().active(), &v.world, "推演前")?;
            let from = v.world.tick;
            for _ in 0..value * 240 {
                advance(&mut v)
            }
            v.away = Some((from, v.world.tick));
            v.world.state.note(
                v.world.tick,
                index,
                if fantasy {
                    format!("推演了{value}年，远征与转职见大陆志。")
                } else {
                    format!("推演了{value}年，兴衰与改名见山河志。")
                },
            );
            store::save_world(db.lock().unwrap().active(), &v.world)?;
        }
        "switch" | "create" if !desktop => {
            let guard = db.lock().unwrap();
            store::save_world(guard.active(), &v.world)?;
            if command == "create" {
                if library::discarded(guard.active(), value)? {
                    return Err("此种子在回收站中，请先恢复或彻底删除".into());
                }
                if v.slots.contains(&value) {
                    return Err("这个种子已经有存档，直接切换即可".into());
                }
                v.world = Save::new_campaign(value, v.world.state.fantasy());
            } else {
                v.world = store::load_seed(guard.active(), value)?;
                if v.world.state.fantasy() != fantasy {
                    return Err("无法跨世界观载入".into());
                }
            }
            store::save_world(guard.active(), &v.world)?;
            v.slots = store::slots(guard.active())?;
            v.points = checkpoint::list(guard.active(), value)?;
            v.role = "观察".into();
            v.school = None;
            v.area = 0;
            v.desktop_area = 0;
            v.away = None;
            v.speed = 1;
        }
        _ if fantasy && value as usize == index => {
            v.world
                .state
                .intervene(v.world.tick, index, &v.role, v.school, &command, target)?;
            store::save_world(db.lock().unwrap().active(), &v.world)?;
        }
        _ => {
            if value as usize != index {
                return Err("地点已经切换，请重新选择".into());
            }
            if fantasy {
                return Err("当前世界观不支持此操作".into());
            }
            let permitted = match v.role.as_str() {
                "掌门" => {
                    matches!(command.as_str(), "放养" | "传功" | "护田" | "扩建" | "招徒")
                        && v.school.is_some()
                        && v.world.state.regions[index].land.owner == v.school
                }
                "天道" => matches!(command.as_str(), "降雨" | "点化" | "造物" | "造境"),
                _ => false,
            };
            if !permitted {
                return Err("当前身份不能在此处执行此操作".into());
            }
            let tick = v.world.tick;
            let r = &mut v.world.state.regions[index];
            let msg = if let Some(uid) =
                target.filter(|_| matches!(command.as_str(), "点化" | "造物"))
            {
                r.bestow(tick, uid, &command)?
            } else {
                r.govern(tick, &command)?
            };
            if let Some(uid) = target {
                if let Some(w) = v
                    .world
                    .state
                    .watches
                    .iter_mut()
                    .find(|w| w.uid == uid && w.region == index)
                {
                    w.entries.push_front(atlas::Notice {
                        tick,
                        region: index,
                        text: msg.clone(),
                    });
                    w.entries.truncate(36)
                }
            }
            v.world.state.note(tick, index, msg);
            store::save_world(db.lock().unwrap().active(), &v.world)?;
        }
    }
    if reset_air {
        v.air = Default::default();
    }
    change(&app, v, false)
}

fn present(v: &mut View) {
    if v.interactive
        || v.hidden
        || v.paused
        || v.layout.fullscreen
        || !(v.prefs.tour || v.prefs.broadcast)
    {
        v.air.suspend();
    } else {
        v.air.run(
            std::time::Instant::now(),
            &v.world,
            &mut v.desktop_area,
            &v.prefs,
        );
    }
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
    if next.prefs.tour != old.prefs.tour
        || next.prefs.highlights != old.prefs.highlights
        || next.prefs.broadcast != old.prefs.broadcast
        || next.prefs.dwell != old.prefs.dwell
    {
        next.air = Default::default();
    }
    present(&mut next);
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
    if old.world.state.fantasy() == next.world.state.fantasy()
        && old.world.tick != next.world.tick
        && next.world.tick.is_multiple_of(30)
    {
        let result = store::save_world(state.lock().unwrap().active(), &next.world);
        if let Err(e) = result {
            report(app, Err(e))
        }
    }
    if force || old.world.state.fantasy() != next.world.state.fantasy() {
        let title = if next.world.state.fantasy() {
            "桌上万象 · 咫尺奇境"
        } else {
            "桌上万象 · 方寸仙土"
        };
        if let Some(w) = app.get_webview_window("mountain") {
            w.set_title(title).map_err(|e| e.to_string())?;
        }
    }
    next.revision += 1;
    state.lock().unwrap().view = next.clone();
    if next.panel_open {
        app.emit_to("panel", "scene", project(&next, false))
            .map_err(|e| e.to_string())?;
    }
    app.emit_to("mountain", "scene", project(&next, true))
        .map_err(|e| e.to_string())
}

fn advance(v: &mut View) {
    v.world.advance();
    if let Some(i) = v.school {
        if v.world.state.regions[i].land.owner != Some(i) {
            v.school = None;
            v.role = "观察".into();
        }
    }
}

// The regular clock updates the owned world in place. Never invoke a
// window operation while holding the state mutex.
fn pulse(app: &AppHandle, batch: u64) -> Result<(), String> {
    let shared = app.state::<Shared>();
    let prefs = {
        let s = shared.lock().unwrap();
        let v = &s.view;
        (v.paused || batch > 1 || (v.world.tick + 1).is_multiple_of(v.speed))
            .then(|| v.prefs.clone())
    };
    let measured = prefs
        .as_ref()
        .map(|p| desktop::measure(app, p))
        .transpose()?;
    let mut s = shared.lock().unwrap();
    let State { view: v, db, stars } = &mut *s;
    let db = if v.world.state.fantasy() { stars } else { db };
    if let Some(layout) = measured.filter(|l| *l != v.layout) {
        let mut next = v.clone();
        drop(s);
        next.layout = layout;
        if !next.paused {
            advance(&mut next)
        }
        return change(app, next, false);
    }
    if v.paused {
        return Ok(());
    }
    // Only batch invisible ticks. Preserve all events and the autosave cadence.
    let steps = if !v.panel_open && (v.hidden || v.layout.fullscreen) {
        batch.min(v.speed)
    } else {
        1
    };
    let before = v.world.tick;
    for _ in 0..steps {
        advance(v)
    }
    present(v);
    v.revision += 1;
    let saved = if v.world.tick / 30 != before / 30 {
        store::save_world(db, &v.world)
    } else {
        Ok(())
    };
    let serialize =
        |desktop| serde_json::to_string(&project(v, desktop)).map_err(|e| e.to_string());
    let panel = v.panel_open.then(|| serialize(false)).transpose()?;
    let sample_every = if v.interactive {
        1
    } else if v.prefs.low_power {
        v.speed.div_ceil(3)
    } else {
        v.speed.div_ceil(8)
    };
    let desktop = (!v.hidden && !v.layout.fullscreen && v.world.tick.is_multiple_of(sample_every))
        .then(|| serialize(true))
        .transpose()?;
    drop(s);
    if let Some(data) = panel {
        app.emit_str_to("panel", "scene", data)
            .map_err(|e| e.to_string())?;
    }
    if let Some(data) = desktop {
        app.emit_str_to("mountain", "scene", data)
            .map_err(|e| e.to_string())?;
    }
    saved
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
        #[cfg(feature = "smoke")]
        smoke::position_panel(app, &w)?;
        #[cfg(not(feature = "smoke"))]
        if w.current_monitor().ok().flatten().is_none() {
            w.center().map_err(|e| e.to_string())?
        }
        w.show().map_err(|e| e.to_string())?;
        w.unminimize().map_err(|e| e.to_string())?;
        #[cfg(not(feature = "smoke"))]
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
        "tour" => v.prefs.tour = !v.prefs.tour,
        "hold" => v.prefs.tour = false,
        "broadcast" => v.prefs.broadcast = !v.prefs.broadcast,
        "reset" => {
            v.role = "观察".into();
            v.school = None;
            v.area = 0;
            v.desktop_area = 0;
            v.hidden = false;
            v.interactive = false;
            v.paused = false;
            v.speed = 1;
            v.prefs = Preferences::default();
            #[cfg(not(feature = "smoke"))]
            if let Some(w) = app.get_webview_window("panel") {
                w.center().map_err(|e| e.to_string())?;
            }
            change(app, v, true)?;
            return panel(app, true);
        }
        "exit" => {
            store::save_world(app.state::<Shared>().lock().unwrap().active(), &v.world)?;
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
                "interact"
                    | "show"
                    | "pause"
                    | "normal"
                    | "fast"
                    | "rapid"
                    | "tour"
                    | "hold"
                    | "broadcast"
            ))
    {
        return Err("请从面板设置".into());
    }
    if id == "save" {
        let p = prefs.ok_or("缺少桌景参数")?;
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
    let show = item("show", "打开桌上万象")?;
    let toggle = item("toggle", "显示 / 隐藏桌景")?;
    let interact = item("interact", "切换桌面交互 / 穿透")?;
    let pause = item("pause", "暂停 / 继续世界")?;
    let power = item("power", "切换省电模式")?;
    let tour = item("tour", "切换自动巡游")?;
    let news = item("broadcast", "切换事件播报")?;
    let reset = item("reset", "找回桌景并恢复默认")?;
    let sep = PredefinedMenuItem::separator(app)?;
    let exit = item("exit", "退出桌上万象")?;
    let menu = Menu::with_items(
        app,
        &[
            &show, &interact, &toggle, &pause, &tour, &news, &power, &reset, &sep, &exit,
        ],
    )?;
    TrayIconBuilder::with_id("desktop-realms")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("桌上万象 · Desktop Realms　左键打开，右键菜单")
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
        .invoke_handler(tauri::generate_handler![
            fetch, control, realm, manage, archive
        ])
        .setup(|app| {
            #[cfg(not(feature = "smoke"))]
            let (db, prefs) = {
                let path = app.path().app_local_data_dir()?;
                std::fs::create_dir_all(&path)?;
                store::open(&path.join("peaks.sqlite3"))?
            };
            #[cfg(feature = "smoke")]
            let (db, prefs) = store::open(std::path::Path::new(":memory:"))?;
            #[cfg(not(feature = "smoke"))]
            let (stars, _) =
                store::open(&app.path().app_local_data_dir()?.join("starbridge.sqlite3"))?;
            #[cfg(feature = "smoke")]
            let (stars, _) = store::open(std::path::Path::new(":memory:"))?;
            let active = store::selected(&db)?;
            let source = if active { &stars } else { &db };
            let world = if active {
                store::resume(source, true, 7102)?
            } else {
                store::read_world(source)?
            };
            store::save_world(source, &world)?;
            let view = View {
                air: Default::default(),
                points: checkpoint::list(source, world.state.seed)?,
                world,
                area: 0,
                desktop_area: 0,
                role: "观察".into(),
                school: None,
                slots: store::slots(source)?,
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
                stars,
            }));
            let a = app.handle();
            // A fast WebView can request a snapshot while the other is still being built.
            // Register the save before starting either WebView.
            for cfg in &a.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(a, cfg)?.build()?;
            }
            tray(a)?;
            change(a, view, true)?;
            #[cfg(feature = "smoke")]
            smoke::position_panel(a, &a.get_webview_window("panel").unwrap())?;
            a.get_webview_window("panel").unwrap().show()?;
            #[cfg(feature = "smoke")]
            smoke::start(a.clone());
            let handle = a.clone();
            std::thread::spawn(move || loop {
                let (delay, batch) = {
                    let state = handle.state::<Shared>();
                    let guard = state.lock().unwrap();
                    if guard.view.paused {
                        (1000, 1)
                    } else if !guard.view.panel_open
                        && (guard.view.hidden || guard.view.layout.fullscreen)
                    {
                        (1000, guard.view.speed)
                    } else {
                        (1000 / guard.view.speed, 1)
                    }
                };
                std::thread::sleep(Duration::from_millis(delay));
                let h = handle.clone();
                if handle
                    .run_on_main_thread(move || report(&h, pulse(&h, batch)))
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
        .expect("无法启动桌上万象");
}
