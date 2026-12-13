use super::*;
use crate::world::Rules;

#[test]
fn repeatable_world_generation_and_separate_slots() {
    let (db, _) = store::open(std::path::Path::new(":memory:")).unwrap();
    let a = store::read_world(&db).unwrap();
    assert_eq!(a.state, atlas::Realm::generate(a.state.seed, None));
    let mut b = Save {
        state: atlas::Realm::generate(44, None),
        ..Save::default()
    };
    assert_ne!(a.state.regions[0].land.sites, b.state.regions[0].land.sites);
    store::save_world(&db, &a).unwrap();
    for _ in 0..100 {
        b.advance()
    }
    store::save_world(&db, &b).unwrap();
    assert_eq!(store::load_seed(&db, a.state.seed).unwrap(), a);
    assert_eq!(store::read_world(&db).unwrap(), b);
}
#[test]
fn journey_and_mid_route_reload() {
    let mut a = Save::default();
    for _ in 0..600 {
        a.advance();
        if !a.state.trips.is_empty() {
            break;
        }
    }
    let first = a.state.trips.first().expect("expected first envoy").clone();
    assert_ne!(first.source, first.destination);
    let mut b: Save = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    for _ in 0..110 {
        a.advance();
        b.advance();
    }
    assert_eq!(a, b);
    assert!(a.state.trips.is_empty());
    assert!(a.state.regions[first.source].land.ties > 0);
    assert!(a.state.regions[first.destination].land.ties > 0);
}
#[test]
fn policy_costs_and_weather() {
    let mut a = Save::default();
    let r = &mut a.state.regions[0];
    let before = r.clone();
    assert!(r.govern(1, "扩建").is_err());
    assert_eq!(*r, before);
    r.govern(1, "造物").unwrap();
    r.govern(1, "扩建").unwrap();
    assert!(r.govern(1, "扩建").is_err());
    r.govern(1, "降雨").unwrap();
    assert_eq!(r.land.boon_until, 91);
    r.govern(1, "传功").unwrap();
    assert_eq!(r.land.policy, "传功");
    r.govern(1, "造物").unwrap();
    r.govern(1, "招徒").unwrap();
    assert_eq!(r.count(), 6);
    let state = serde_json::to_value(&*r).unwrap();
    let entry = &state["milestones"][0];
    assert_eq!(entry["uid"], state["disciples"][5]["life"]["uid"]);
    assert_eq!(entry["who"], 5);
    assert!(entry["text"].as_str().unwrap().contains("拜"));
    assert!(r.govern(1, "招徒").is_err());
    r.govern(1, "造境").unwrap();
    assert_eq!(r.land.sites.len(), 7);
    r.govern(1, "点化").unwrap();
    assert!(r.govern(1, "无效").is_err());
}
#[test]
fn hundred_seeds_two_centuries() {
    let mut expanded = 0;
    for seed in 1..=100 {
        let mut realm = atlas::Realm::generate(seed, None);
        for t in 1..=48000 {
            realm.advance(t);
            if t % 240 == 0 {
                assert!(realm.valid(), "seed {seed} tick {t}")
            }
        }
        if realm.regions.iter().any(|d| d.land.sites.len() > 6) {
            expanded += 1
        }
        assert_eq!(realm.notices.len(), 64);
    }
    assert!(expanded > 90, "only {expanded} grew new facilities");
}

#[test]
fn town_names_history_and_terrain_survive_upgrade() {
    let (db, _) = store::open(std::path::Path::new(":memory:")).unwrap();
    store::read_world(&db).unwrap();
    let mut old = world::World::<qinglan::Qinglan>::default();
    for _ in 0..1234 {
        old.advance()
    }
    db.execute(
        "INSERT INTO worlds VALUES ('qinglan-3',?1)",
        [serde_json::to_string(&old).unwrap()],
    )
    .unwrap();
    let current = store::read_world(&db).unwrap();
    let home = &current.state.regions[0];
    assert_eq!(home.land.name, "青岚山");
    assert_eq!(home.land.coord(1), 146);
    assert_eq!(current.tick, 1234);
    let archived = serde_json::to_value(home).unwrap();
    assert_eq!(archived["disciples"][0]["name"], "许照");
    assert!(archived["events"][0]["uid"].as_u64().unwrap() > 0);
    assert_eq!(
        archived["pills"],
        serde_json::to_value(old.state).unwrap()["pills"]
    );
}
#[test]
fn generations_relics_skills_and_snapshots() {
    let mut w = Save::default();
    // At 0.7 lifespans an entire cohort may still be alive after 258 years.
    for _ in 0..240 * 1400 {
        w.advance()
    }
    let data = serde_json::to_value(&w).unwrap();
    for area in data["state"]["regions"].as_array().unwrap() {
        let established = w.tick - area["land"]["since"].as_u64().unwrap() > 240 * 1100;
        if established {
            assert!(!area["retired"].as_array().unwrap().is_empty());
            assert!(area["disciples"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| !d["life"]["master"].as_str().unwrap().is_empty()));
        }
        assert!(area["retired"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| !d["relic"].as_str().unwrap().is_empty()));
    }
    assert!(data["state"]["regions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["retired"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| !d["method"].as_str().unwrap().is_empty())));
}
#[test]
fn upgrade_061_and_branch_authority() {
    let (db, _) = store::open(std::path::Path::new(":memory:")).unwrap();
    let mut w = store::read_world(&db).unwrap();
    for _ in 0..500 {
        w.advance();
    }
    let mut v = serde_json::to_value(&w).unwrap();
    v["ruleset_version"] = 1.into();
    let d = &mut v["state"]["regions"][0]["disciples"][0];
    d["level"] = 9.into();
    d["founded"] = true.into();
    d["life"]["stage"] = 2.into();
    d["life"]["merit"] = 0.into();
    for r in v["state"]["regions"].as_array_mut().unwrap() {
        for k in [
            "owner",
            "population",
            "era",
            "heritage",
            "since",
            "former",
            "lean",
        ] {
            r["land"].as_object_mut().unwrap().remove(k);
        }
        for d in r["disciples"].as_array_mut().unwrap() {
            for k in ["years", "path", "pouch", "effort"] {
                d["life"].as_object_mut().unwrap().remove(k);
            }
        }
    }
    db.execute("INSERT INTO soil VALUES(7102,?1)", [v.to_string()])
        .unwrap();
    let upgraded = store::load_seed(&db, 7102).unwrap();
    assert_eq!(upgraded.ruleset_version, 3);
    assert_eq!(upgraded.tick, w.tick);
    for (i, owner) in [Some(0), Some(0), None, None, None, Some(5)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(upgraded.state.regions[i].land.owner, owner);
    }
    let state = serde_json::to_value(&upgraded.state.regions[0]).unwrap();
    assert_eq!(state["disciples"][0]["level"], 13);
    assert_eq!(state["disciples"][0]["life"]["stage"], 2);
    assert_eq!(state["events"], v["state"]["regions"][0]["events"]);
    store::save_world(&db, &upgraded).unwrap();
    assert_eq!(store::read_world(&db).unwrap(), upgraded);
}
#[test]
fn smoke_fixture() {
    let Some(path) = std::env::var_os("REALMS_FIXTURE") else {
        return;
    };
    let is_fantasy = std::env::var_os("STAR_FIXTURE").is_some();
    let mut w = Save::new_campaign(7102, is_fantasy);
    for _ in 0..if is_fantasy { 4809 } else { 8001 } {
        w.advance()
    }
    let v = View {
        air: Default::default(),
        points: vec![],
        world: w,
        prefs: Preferences::default(),
        layout: Layout::default(),
        hidden: false,
        interactive: true,
        shortcut: "Ctrl+Alt+F8".into(),
        paused: false,
        panel_open: true,
        speed: 1,
        away: None,
        revision: 0,
        area: 0,
        desktop_area: 0,
        role: "观察".into(),
        school: None,
        slots: vec![7102],
    };
    std::fs::write(&path, serde_json::to_vec(&project(&v, false)).unwrap()).unwrap();
    let regions = (0..v.world.state.regions.len())
        .map(|area| {
            let mut sample = v.clone();
            sample.desktop_area = area;
            sample.area = area;
            serde_json::to_value(project(&sample, false)).unwrap()
        })
        .collect::<Vec<_>>();
    std::fs::write(
        std::path::Path::new(&path).with_extension("regions.json"),
        serde_json::to_vec(&regions).unwrap(),
    )
    .unwrap()
}
