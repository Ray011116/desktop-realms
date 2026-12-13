//! Opt-in Windows smoke build. Drive this app's own controls with an in-memory database.
use super::*;
use std::thread::sleep;
pub fn position_panel(app: &AppHandle, window: &tauri::WebviewWindow) -> Result<(), String> {
    window.set_focusable(false).map_err(|e| e.to_string())?;
    let primary = app.primary_monitor().map_err(|e| e.to_string())?;
    let screens = app.available_monitors().map_err(|e| e.to_string())?;
    let monitor = screens
        .iter()
        .find(|s| {
            primary
                .as_ref()
                .is_some_and(|p| p.position() != s.position())
        })
        .or(primary.as_ref())
        .ok_or("missing screen")?;
    let work = monitor.work_area();
    let width = (work.size.width - 48).min(1100);
    window
        .set_position(tauri::PhysicalPosition::new(
            work.position.x + 24,
            work.position.y + 40,
        ))
        .map_err(|e| e.to_string())?;
    window
        .set_size(tauri::PhysicalSize::new(
            width,
            900_u32.min(work.size.height - 120),
        ))
        .map_err(|e| e.to_string())?;
    println!(
        "Panel on {:?} {:?}",
        monitor.name(),
        window.outer_position()
    );
    Ok(())
}
use windows_sys::Win32::{
    Foundation::POINT,
    UI::WindowsAndMessaging::{
        GetWindowLongW, GetWindowThreadProcessId, WindowFromPoint, GWL_EXSTYLE, WS_EX_LAYERED,
        WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    },
};
fn frame(window: &tauri::WebviewWindow) -> Result<String, Box<dyn std::error::Error>> {
    let (tx, rx) = std::sync::mpsc::channel();
    window.eval_with_callback(
        r#"(()=>{
            let c=document.querySelector('canvas[data-ready]');
            let bytes=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
            return bytes.reduce((sum,x)=>Math.imul(31,sum)+x|0,0);
        })()"#,
        move |s| {
            let _ = tx.send(s);
        },
    )?;
    Ok(rx.recv_timeout(Duration::from_secs(2))?)
}
fn check(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let mountain = app.get_webview_window("mountain").unwrap();
    let panel = app.get_webview_window("panel").unwrap();
    let wait = |predicate: fn(&View) -> bool| -> Result<(), String> {
        for _ in 0..60 {
            if predicate(&snapshot(app.clone())) {
                return Ok(());
            }
            sleep(Duration::from_millis(100));
        }
        let v = snapshot(app.clone());
        if let Some(panel) = app.get_webview_window("panel") {
            let _ = panel.eval_with_callback("document.body.innerText.slice(0,600)", |s| {
                println!("Panel at timeout {s}")
            });
            sleep(Duration::from_millis(250));
        }
        Err(format!(
            "UI response timeout at tick {} speed {} area {}/{} anchor {} interactive {} role {} fantasy {}",
            v.world.tick, v.speed, v.area, v.desktop_area, v.prefs.anchor, v.interactive, v.role, v.world.state.fantasy()
        ))
    };
    let click = |name: &str| {
        println!("Panel click {name}");
        app.get_webview_window("panel").unwrap().eval(format!("Array.from(document.querySelectorAll('button')).find(b=>b.textContent.startsWith('{name}'))?.click()"))
    };
    let call = |id: &'static str| {
        let a = app.clone();
        app.run_on_main_thread(move || report(&a, action(&a, id)))
    };
    // In-memory test profile only. A foreground fullscreen app otherwise
    // legitimately hides the toolbar before the native hit test can run.
    let show_test_ridge = || -> Result<(), String> {
        let h = app.clone();
        app.run_on_main_thread(move || {
            let mut v = snapshot(h.clone());
            v.prefs.hide_fullscreen = false;
            v.prefs.highlights = false;
            report(&h, change(&h, v, false));
        })
        .map_err(|e| e.to_string())?;
        wait(|v| !v.prefs.hide_fullscreen && !v.layout.fullscreen)
    };
    show_test_ridge()?;
    if panel.title()? != "桌上万象" || mountain.title()? != "桌上万象 · 方寸仙土" {
        return Err("Unexpected application or initial realm title".into());
    }
    for w in [&panel, &mountain] {
        let mut result = String::new();
        for _ in 0..30 {
            let (tx, rx) = std::sync::mpsc::channel();
            w.eval_with_callback(
                r#"(()=>{
        const c=document.querySelector('canvas[data-ready]');
        if(!c)return document.body.className+' '+document.body.innerText.slice(0,220);
        const ctx=c.getContext('2d');
        return [ctx.getImageData(0,0,1,1).data[3],ctx.getImageData(5,131,1,1).data[3]];
        })()"#,
                move |s| {
                    let _ = tx.send(s);
                },
            )?;
            result = rx.recv_timeout(Duration::from_secs(2))?;
            if result.starts_with('[') {
                break;
            }
            sleep(Duration::from_millis(120));
        }
        println!("Webview {}: {}", w.label(), result);
        if result
            != if w.label() == "mountain" {
                "[0,255]"
            } else {
                "[255,255]"
            }
        {
            return Err("unexpected canvas or alpha".into());
        }
    }
    panel.eval("document.querySelector('.members button').click()")?;
    sleep(Duration::from_millis(350));
    let (tx, rx) = std::sync::mpsc::channel();
    panel.eval_with_callback("document.querySelector('.observeHead h2')?.textContent+' '+document.querySelector('.journal')?.innerText",move|s|{let _=tx.send(s);})?;
    let status = rx.recv_timeout(Duration::from_secs(2))?;
    if !status.contains("跟随 · ") || !status.contains("炼气") || !status.contains("心愿") {
        return Err(format!("follow failed {status}").into());
    }
    println!("Follow + journal OK");
    click("关注")?;
    wait(|v| v.world.state.watches.len() == 1)?;
    click("牵挂")?;
    sleep(Duration::from_millis(200));
    click("前往跟随")?;
    sleep(Duration::from_millis(180));
    click("10 倍")?;
    wait(|v| v.speed == 10)?;
    let before = snapshot(app.clone()).world.tick;
    sleep(Duration::from_millis(1900));
    if snapshot(app.clone()).world.tick < before + 6 {
        return Err("speed change failed".into());
    }
    click("1 倍")?;
    wait(|v| v.speed == 1)?;
    println!("World speed OK");
    // Compare what WebView2 actually displays, not just the shared Rust state.
    let h = app.clone();
    app.run_on_main_thread(move || {
        let mut v = snapshot(h.clone());
        for _ in 0..8000 {
            v.world.advance();
        }
        report(&h, change(&h, v, false))
    })?;
    wait(|v| v.world.tick >= 8000)?;

    sleep(Duration::from_millis(300));
    for (speed, region) in [(5, 2), (10, 4)] {
        click(&format!("{speed} 倍"))?;
        panel.eval(format!("(()=>{{let el=document.querySelector('.zonebar select'); el.value='{region}'; el.dispatchEvent(new Event('change',{{bubbles:true}}))}})()"))?;
        sleep(Duration::from_millis(350));
        for w in [&panel, &mountain] {
            w.eval(r#"(()=>{
                let c=document.querySelector('canvas');
                let sample=()=>c.dataset.region+'/'+c.dataset.events;
                window.samples=[sample()];
                window.watch=new MutationObserver(()=>window.samples.push(sample()));
                window.watch.observe(c,{attributes:true,attributeFilter:['data-region','data-events']});
            })()"#)?;
        }
        sleep(Duration::from_millis(1200));
        let mut good = true;
        for (w, expect) in [
            (&panel, format!("{region}/60")),
            (&mountain, "0/0".to_string()),
        ] {
            let (tx, rx) = std::sync::mpsc::channel();
            w.eval_with_callback(
                "(()=>{window.watch.disconnect();return [...new Set(window.samples)].join(',')})()",
                move |s| {
                    let _ = tx.send(s);
                },
            )?;
            let seen = rx.recv_timeout(Duration::from_secs(2))?;
            println!("{speed}x {} region/events: {seen}", w.label());
            good &= seen == format!("\"{expect}\"");
        }
        if !good {
            return Err("scene crossed window boundary".into());
        }
        panel.eval("document.querySelector('.members button').click()")?;
        sleep(Duration::from_millis(220));
        for mode in ["个人行迹", "修炼纪要"] {
            click(mode)?;
            sleep(Duration::from_millis(200));
            let (tx, rx) = std::sync::mpsc::channel();
            panel.eval_with_callback(
                "document.querySelectorAll('.journal .entries button').length",
                move |s| {
                    let _ = tx.send(s);
                },
            )?;
            let rows = rx.recv_timeout(Duration::from_secs(2))?;
            println!("{speed}x {mode}: {rows}");
            if rows.parse::<u32>()? == 0 {
                return Err("journal missing".into());
            }
        }
    }
    click("1 倍")?;
    wait(|v| v.speed == 1)?;
    panel.eval("(()=>{let el=document.querySelector('.zonebar select');el.value='0';el.dispatchEvent(new Event('change',{bubbles:true}))})()")?;
    wait(|v| v.area == 0)?;
    for _ in 0..40 {
        let (tx, rx) = std::sync::mpsc::channel();
        panel.eval_with_callback("document.querySelector('canvas').dataset.region==='0' && [...document.querySelectorAll('.places button')].some(b=>b.textContent==='灵田')",move|s|{let _=tx.send(s);})?;
        if rx.recv_timeout(Duration::from_secs(2))? == "true" {
            break;
        }
        sleep(Duration::from_millis(100))
    }
    sleep(Duration::from_millis(160));
    click("灵田")?;
    sleep(Duration::from_millis(400));
    click("定在桌面")?;
    wait(|v| v.prefs.anchor == v.world.state.regions[0].land.coord(1) as u32)?;
    click("桌面交互")?;
    wait(|v| v.interactive)?;
    sleep(Duration::from_millis(450));
    if unsafe { GetWindowLongW(mountain.hwnd()?.0, GWL_EXSTYLE) } as u32 & WS_EX_TRANSPARENT != 0 {
        return Err("interactive HWND still transparent to clicks".into());
    }
    let pos = mountain.outer_position()?;
    let hit = unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_ROOT};
        GetAncestor(
            WindowFromPoint(POINT {
                x: pos.x + 32,
                y: pos.y + 25,
            }),
            GA_ROOT,
        )
    };
    if hit != mountain.hwnd()?.0 {
        return Err(format!(
            "toolbar did not receive Windows hit-test at {pos:?}, visible={} layout={:?}",
            mountain.is_visible()?,
            snapshot(app.clone()).layout
        )
        .into());
    }
    println!("Windows hit-test reached overlay");
    let desk =
        |selector: &str| mountain.eval(format!("document.querySelector('{selector}').click()"));
    desk(".rail:nth-child(2) button")?;
    sleep(Duration::from_millis(300));
    let (tx, rx) = std::sync::mpsc::channel();
    mountain.eval_with_callback("document.querySelector('.dock')?.innerText", move |s| {
        let _ = tx.send(s);
    })?;
    let result = rx.recv_timeout(Duration::from_secs(2))?;
    println!("Dock {result}");
    if !result.contains("取消跟随") {
        return Err("desktop follow failed".into());
    }
    desk(".rail [title=下一处]")?;
    wait(|v| v.desktop_area == 1 && v.area == 0)?;
    sleep(Duration::from_millis(160));
    mountain.eval("Array.from(document.querySelectorAll('.rail button')).find(b=>b.textContent==='牵挂').click()")?;
    sleep(Duration::from_millis(200));
    desk(".rail:nth-child(2) button")?;
    wait(|v| v.desktop_area == 0)?;
    sleep(Duration::from_millis(220));
    let (tx, rx) = std::sync::mpsc::channel();
    mountain.eval_with_callback(
        "document.querySelector('.rail:nth-child(2)').innerText.includes('取消跟随')",
        move |s| {
            let _ = tx.send(s);
        },
    )?;
    if rx.recv_timeout(Duration::from_secs(2))? != "true" {
        return Err("remote follow failed".into());
    }
    println!("Cross-region watch follow OK");
    let desk_click = |name: &str| {
        mountain.eval(format!("Array.from(document.querySelectorAll('button')).find(b=>b.textContent.includes('{name}'))?.click()"))
    };
    sleep(Duration::from_millis(180));
    desk_click("操作")?;
    sleep(Duration::from_millis(160));
    desk_click("天道")?;
    wait(|v| v.role == "天道")?;
    desk_click("赐丹")?;
    wait(|v| {
        v.world
            .state
            .notices
            .front()
            .is_some_and(|n| n.text.contains("赐下"))
    })?;
    desk_click("掌门")?;
    wait(|v| v.role == "掌门")?;
    desk_click("扩建")?;
    wait(|v| {
        v.world
            .state
            .notices
            .front()
            .is_some_and(|n| n.text.contains("扩建"))
    })?;
    desk_click("观察")?;
    wait(|v| v.role == "观察")?;
    println!("Overlay scoped interventions OK");
    desk_click("操作")?;
    sleep(Duration::from_millis(160));
    desk(".pass")?;
    wait(|v| !v.interactive)?;
    println!(
        "Desktop input and region switches OK, global shortcut registered: {}",
        snapshot(app.clone()).shortcut
    );
    click("山河")?;
    sleep(Duration::from_millis(200));
    click("掌门")?;
    wait(|v| v.role == "掌门")?;
    click("护田")?;
    wait(|v| v.world.state.regions[0].land.policy == "护田")?;
    click("天道")?;
    wait(|v| v.role == "天道")?;
    click("降雨")?;
    wait(|v| v.world.state.regions[0].land.boon_until > 0)?;
    click("观察")?;
    wait(|v| v.role == "观察")?;
    println!("Management and creator actions OK");
    click("天道")?;
    wait(|v| v.role == "天道")?;
    sleep(Duration::from_millis(200));
    panel.eval("(()=>{const el=document.querySelector('.orders select');el.selectedIndex=1;el.dispatchEvent(new Event('change',{bubbles:true}))})()")?;
    sleep(Duration::from_millis(150));
    click("赐丹")?;
    wait(|v| {
        v.world
            .state
            .notices
            .front()
            .is_some_and(|n| n.text.contains("行囊"))
    })?;
    click("掌门")?;
    wait(|v| v.school == Some(0))?;
    panel.eval("document.querySelectorAll('.lands button')[5].click()")?;
    wait(|v| v.area == 5 && v.school == Some(0))?;
    sleep(Duration::from_millis(200));
    click("改任")?;
    wait(|v| v.school == Some(5))?;
    click("观察")?;
    wait(|v| v.school.is_none())?;
    let before = snapshot(app.clone()).world.tick;
    click("推演 10 年")?;
    sleep(Duration::from_millis(180));
    click("确认 10 年")?;
    sleep(Duration::from_millis(500));
    let after = snapshot(app.clone());
    if after.world.tick < before + 2400 || after.world.state.history.is_empty() {
        return Err("year skip failed".into());
    }
    println!("Private inventory, changing schools and years OK");
    click("手动留档")?;
    wait(|v| v.points.len() == 2)?;
    sleep(Duration::from_millis(200));
    panel.eval("document.querySelectorAll('.points .strip:last-child button')[0].click()")?;
    sleep(Duration::from_millis(180));
    click("保留当前并恢复")?;
    wait(|v| v.paused && v.points.len() == 3 && v.area == 0)?;
    if snapshot(app.clone()).world.tick > before + 10 {
        return Err("checkpoint restored wrong tick".into());
    }
    click("继续世界")?;
    wait(|v| !v.paused)?;
    println!("Checkpoints OK");
    let hit_control = |selector: &str| -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..30 {
            let (tx, rx) = std::sync::mpsc::channel();
            panel.eval_with_callback(format!("(()=>{{const b=document.querySelector('{selector}');if(!b||b.disabled)return false;b.click();return true}})()"),move |s|{let _=tx.send(s);})?;
            if rx.recv_timeout(Duration::from_secs(2))? == "true" {
                sleep(Duration::from_millis(180));
                return Ok(());
            }
            sleep(Duration::from_millis(100))
        }
        Err(format!("Missing control {selector}").into())
    };
    hit_control(".manage")?;
    hit_control(".new-world summary")?;
    hit_control(".start-world")?;
    if snapshot(app.clone()).slots.len() != 1 {
        return Err("Missing new-world confirmation".into());
    }
    hit_control(".start-world")?;
    wait(|v| v.slots.len() == 2)?;
    panel.eval("(()=>{let el=document.querySelector('.atlas select'); el.value='7102';el.dispatchEvent(new Event('change',{bubbles:true}))})()")?;
    wait(|v| v.world.state.seed == 7102 && v.slots.len() == 2)?;
    println!("Separate worlds restored");
    hit_control(".manage")?;
    hit_control(".shortlist")?;
    hit_control(".remove")?;
    hit_control(".confirm-remove")?;
    wait(|v| v.slots == [7102])?;
    hit_control(".library .strip button:nth-child(2)")?;
    hit_control(".shelf input")?;
    click("恢复所选")?;
    wait(|v| v.slots.len() == 2 && v.world.state.seed == 7102)?;
    println!("World creation confirmation, discard and recovery OK");
    click("门谱")?;
    sleep(Duration::from_millis(350));
    let (tx, rx) = std::sync::mpsc::channel();
    panel.eval_with_callback(
        "document.querySelectorAll('.legacy button').length",
        move |s| {
            let _ = tx.send(s);
        },
    )?;
    if rx.recv_timeout(Duration::from_secs(2))?
        != snapshot(app.clone()).world.state.regions[0]
            .count()
            .to_string()
    {
        return Err("lineage failed".into());
    }
    click("桌面设置")?;
    sleep(Duration::from_millis(240));
    click("省电模式")?;
    wait(|v| v.prefs.low_power)?;
    println!("WebView2 panel rendered, SQLite + switch IPC OK");
    click("月色")?;
    wait(|v| v.prefs.light == "night")?;
    click("暂停世界")?;
    wait(|v| v.paused)?;
    sleep(Duration::from_millis(300));
    let still = frame(&mountain)?;
    sleep(Duration::from_millis(450));
    if still == "null" || frame(&mountain)? != still {
        return Err("pause failed".into());
    }
    click("隐藏桌景")?;
    wait(|v| v.hidden)?;
    if mountain.is_visible()? {
        return Err("hide failed".into());
    }
    click("收起面板")?;
    wait(|v| !v.panel_open)?;
    drop(panel);
    sleep(Duration::from_millis(300));
    if app.get_webview_window("panel").is_some() || app.tray_by_id("desktop-realms").is_none() {
        return Err("tray/close failed".into());
    }
    call("reset")?;
    wait(|v| v.panel_open && !v.paused && !v.hidden && !v.prefs.low_power)?;
    show_test_ridge()?;
    println!("Pause, hide, tray registration, panel restore OK");
    sleep(Duration::from_millis(1200));
    let panel = app.get_webview_window("panel").ok_or("panel missing")?;
    click("桌面设置")?;
    sleep(Duration::from_millis(240));
    let v = snapshot(app.clone());
    let l = &v.layout;
    println!("Layout: {l:?}");
    let pos = mountain.outer_position()?;
    let size = mountain.outer_size()?;
    let handle = mountain.hwnd()?.0;
    let style = unsafe { GetWindowLongW(handle, GWL_EXSTYLE) } as u32;
    println!("HWND {pos:?} {size:?} extended styles {style:x}");
    if !mountain.is_visible()?
        || pos.x != l.left
        || pos.y != l.top
        || size.width != l.width
        || size.height != l.height
    {
        return Err("native dimensions or visibility mismatch".into());
    }
    if style & WS_EX_LAYERED == 0 || style & WS_EX_TRANSPARENT == 0 || style & WS_EX_TOPMOST == 0 {
        return Err("window styles incorrect".into());
    }
    let mut pid = 0;
    unsafe {
        let hit = WindowFromPoint(POINT {
            x: l.left + 8,
            y: l.top + l.height as i32 - 5,
        });
        GetWindowThreadProcessId(hit, &mut pid);
    }
    if pid == std::process::id() {
        return Err("mouse blocked by overlay".into());
    }
    println!("WindowFromPoint bypasses ridge");
    if l.screens.iter().any(|d| !d.primary) {
        panel.eval("(()=>{const el=document.querySelector('#monitor');el.selectedIndex=Array.from(el.options).findIndex((o,i)=>i>0&&!o.text.includes('主屏'));el.dispatchEvent(new Event('change',{bubbles:true}))})()")?;
        wait(|v| {
            v.layout
                .screens
                .iter()
                .any(|d| !d.primary && d.id == v.layout.active_monitor)
        })?;
        sleep(Duration::from_millis(650));
        let s = snapshot(app.clone()).layout;
        let p = mountain.outer_position()?;
        let size = mountain.outer_size()?;
        println!("Second display {p:?} {size:?} target {s:?}");
        if (p.x, p.y, size.width, size.height) != (s.left, s.top, s.width, s.height) {
            return Err("secondary monitor mismatch".into());
        }
        call("reset")?;
        wait(|v| v.prefs.monitor.is_empty())?;
        show_test_ridge()?;
    }
    click("始终置顶")?;
    wait(|v| !v.prefs.on_top)?;
    sleep(Duration::from_millis(200));
    if unsafe { GetWindowLongW(handle, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST != 0 {
        return Err("topmost not disabled".into());
    }
    println!("TOPMOST off OK");
    click("始终置顶")?;
    wait(|v| v.prefs.on_top)?;
    call("pause")?;
    wait(|v| v.paused)?;
    let old = snapshot(app.clone());
    click("咫尺奇境")?;
    wait(|v| {
        v.world.state.fantasy() && v.world.tick == 0 && v.slots.len() == 1 && v.points.is_empty()
    })?;
    if mountain.title()? != "桌上万象 · 咫尺奇境" {
        return Err("Overlay title did not follow realm switch".into());
    }
    println!("Desktop Realms panel and both overlay titles OK");
    sleep(Duration::from_millis(320));
    click("会长")?;
    wait(|v| v.role == "会长")?;
    click("育新")?;
    wait(|v| v.world.state.regions[0].land.policy == "育新")?;
    click("造物主")?;
    wait(|v| v.role == "造物主")?;
    sleep(Duration::from_millis(180));
    panel.eval("(()=>{const e=document.querySelector('.orders select');e.selectedIndex=1;e.dispatchEvent(new Event('change',{bubbles:true}))})()")?;
    sleep(Duration::from_millis(150));
    click("赐福")?;
    wait(|v| {
        v.world.state.regions[0]
            .guild
            .as_ref()
            .is_some_and(|g| g.members[0].experience == 6)
    })?;
    click("观察")?;
    wait(|v| v.role == "观察")?;
    panel.eval("document.querySelector('.members button').click()")?;
    sleep(Duration::from_millis(200));
    click("关注")?;
    wait(|v| v.world.state.watches.len() == 1)?;
    click("大陆")?;
    sleep(Duration::from_millis(180));
    click("推演 10 年")?;
    sleep(Duration::from_millis(150));
    click("确认 10 年")?;
    wait(|v| v.world.tick == 2400 && v.points.len() == 1)?;
    let check_page = |js: &str| -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..40 {
            let (tx, rx) = std::sync::mpsc::channel();
            panel.eval_with_callback(js.to_string(), move |s| {
                let _ = tx.send(s);
            })?;
            if rx.recv_timeout(Duration::from_secs(2))? == "true" {
                return Ok(());
            }
            sleep(Duration::from_millis(100))
        }
        Err(format!("Panel condition failed: {js}").into())
    };
    check_page("document.querySelector('.market')?.textContent.includes('市价') && document.querySelectorAll('.leagueList button').length>=6")?;
    click("牵挂")?;
    check_page("document.querySelectorAll('.annual button').length>0 && document.querySelectorAll('.gazette select option').length===10")?;
    click("人物与家系")?;
    check_page("document.querySelectorAll('.portraitBook nav button').length>=9")?;
    click("到他身边")?;
    check_page("document.querySelector('.wishline')?.textContent.includes('心愿') && !!document.querySelector('.taleBook, .kinbar')")?;
    click("全景")?;
    check_page("document.querySelector('.taleBook')?.textContent.includes('失手')")?;
    println!("Aspirations, market, leagues, decade of issues, biography follow and story log OK");
    click("公会")?;
    sleep(Duration::from_millis(320));
    let (tx, rx) = std::sync::mpsc::channel();
    panel.eval_with_callback(
        "document.querySelectorAll('.roster button').length",
        move |s| {
            let _ = tx.send(s);
        },
    )?;
    if rx.recv_timeout(Duration::from_secs(2))? != "9" {
        return Err("roster not visible".into());
    }
    let saved = snapshot(app.clone());
    click("桌面交互")?;
    wait(|v| v.interactive)?;
    sleep(Duration::from_millis(350));
    desk(".rail [title=下一处]")?;
    wait(|v| v.desktop_area == 1 && v.area == 0)?;
    desk(".crossing")?;
    wait(|v| !v.world.state.fantasy())?;
    let back = snapshot(app.clone());
    if back.world != old.world || back.points != old.points {
        return Err("cultivation save was altered".into());
    }
    sleep(Duration::from_millis(350));
    desk(".crossing")?;
    wait(|v| v.world.state.fantasy())?;
    let next = snapshot(app.clone());
    if next.world != saved.world || next.points != saved.points || next.role != "观察" {
        return Err("fantasy save was altered".into());
    }
    sleep(Duration::from_millis(350));
    desk(".pass")?;
    wait(|v| !v.interactive)?;
    click("方寸仙土")?;
    wait(|v| !v.world.state.fantasy())?;
    call("pause")?;
    wait(|v| !v.paused)?;
    println!("Same seed, both switches, watches, guild, divine commands, isolated checkpoints and exact resume OK");
    let h = app.clone();
    app.run_on_main_thread(move || {
        let mut v = snapshot(h.clone());
        v.prefs.dwell = 6;
        v.prefs.tour = true;
        v.prefs.broadcast = true;
        report(&h, change(&h, v, false))
    })?;
    wait(|v| v.prefs.tour && v.prefs.dwell == 6)?;
    let tick = snapshot(app.clone()).world.tick;
    click("收起面板")?;
    wait(|v| !v.panel_open)?;
    sleep(Duration::from_secs(2));
    println!("Sampling background operation");
    let first = frame(&mountain)?;
    sleep(Duration::from_secs(8));
    if first == "null" || frame(&mountain)? == first {
        return Err("background animation stalled".into());
    }
    if snapshot(app.clone()).world.tick <= tick + 4 {
        return Err("background simulation stalled".into());
    }
    println!("Background clock OK");
    let before = snapshot(app.clone());
    let (tx, rx) = std::sync::mpsc::channel();
    mountain.eval_with_callback("document.querySelector('.tour-label')?.textContent+'|'+document.querySelector('.bulletin p')?.textContent",move|s|{let _=tx.send(s);})?;
    let headline = rx.recv_timeout(Duration::from_secs(2))?;
    println!("On air {headline}");
    if headline.contains("undefined")
        || before
            .air
            .site(&before.world, before.desktop_area)
            .is_none()
    {
        return Err("No desktop broadcast or closeup".into());
    }
    sleep(Duration::from_secs(11));
    let after = snapshot(app.clone());
    if before.area != after.area || before.desktop_area == after.desktop_area {
        return Err("Tour failed or moved panel".into());
    }
    println!("Passive tour, local focus, live bulletin and independent camera OK");
    let destination = after.air.story.as_ref().ok_or("No story to visit")?.region;
    call("interact")?;
    wait(|v| v.interactive)?;
    sleep(Duration::from_millis(400));
    desk(".visit-news")?;
    wait(|v| !v.prefs.tour)?;
    if snapshot(app.clone()).desktop_area != destination {
        return Err("News opened wrong region".into());
    }
    println!("Jump from bulletin OK");
    for fantasy in [false, true] {
        let mut scene = Save::new_campaign(7102, fantasy);
        let mut region = 3;
        let mut air = qinglan::air::Air::default();
        let now = std::time::Instant::now();
        for _ in 0..24000 {
            air.run(now, &scene, &mut region, &Preferences::default());
            if air.closeup.is_some() {
                break;
            }
            scene.advance();
        }
        let story = air.story.as_ref().ok_or("No natural highlight")?.clone();
        let h = app.clone();
        app.run_on_main_thread(move || {
            let mut v = snapshot(h.clone());
            v.prefs.tour = true;
            v.prefs.highlights = true;
            v.interactive = false;
            v.paused = true;
            v.desktop_area = region;
            v.world = scene;
            report(&h, change(&h, v, false));
            let mut cut = snapshot(h.clone());
            cut.air = air;
            report(&h, change(&h, cut, false));
        })?;
        sleep(Duration::from_millis(700));
        let (tx, rx) = std::sync::mpsc::channel();
        mountain.eval_with_callback("document.querySelector('.tour-label')?.textContent+'|'+document.querySelector('.bulletin p')?.textContent",move|s|{let _=tx.send(s);})?;
        let text = rx.recv_timeout(Duration::from_secs(2))?;
        if !text.contains("现场") || !text.contains(&story.text) {
            return Err(format!("Closeup failed {text}").into());
        }
        println!("Natural event fantasy={fantasy} {text}");
    }
    Ok(())
}
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        sleep(Duration::from_millis(1700));
        if std::env::var_os("REALMS_BENCH").is_some() {
            let h = app.clone();
            app.run_on_main_thread(move || {
                let mut v = snapshot(h.clone());
                if std::env::var("REALMS_BENCH").as_deref() == Ok("stars") {
                    v.world = store::resume(&h.state::<Shared>().lock().unwrap().stars, true, 7102)
                        .unwrap();
                    for _ in 0..4809 {
                        v.world.advance()
                    }
                    println!("Fantasy bench, {} regions", v.world.state.regions.len());
                }
                v.prefs.hide_fullscreen = false;
                report(&h, change(&h, v, false));
                report(&h, panel(&h, false));
            })
            .unwrap();
            for id in ["normal", "power", "toggle"] {
                let h = app.clone();
                app.run_on_main_thread(move || report(&h, action(&h, id)))
                    .unwrap();
                sleep(Duration::from_secs(4));
                let v = snapshot(app.clone());
                println!(
                    "BENCH {id} {} {} {} {}",
                    v.panel_open, v.hidden, v.world.tick, v.layout.width
                );
                sleep(Duration::from_secs(14));
            }
            app.exit(0);
            return;
        }
        match check(&app) {
            Ok(()) => {
                println!("Native smoke passed");
                let h = app.clone();
                app.run_on_main_thread(move || report(&h, action(&h, "exit")))
                    .unwrap();
                sleep(Duration::from_secs(5));
                eprintln!("Exit timed out");
                app.exit(1)
            }
            Err(e) => {
                eprintln!("Native smoke failed: {e}");
                app.exit(1)
            }
        }
    });
}
