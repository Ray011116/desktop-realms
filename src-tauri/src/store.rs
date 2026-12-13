use crate::desktop::Preferences;
use crate::Save;
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

pub fn open(path: &Path) -> Result<(Connection, Preferences), Box<dyn std::error::Error>> {
    let db = Connection::open(path)?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS session (id INTEGER PRIMARY KEY CHECK(id=1),fantasy INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS settings (id INTEGER PRIMARY KEY CHECK (id=1), json TEXT NOT NULL);")?;
    let raw: Option<String> = db
        .query_row("SELECT json FROM settings WHERE id=1", [], |r| r.get(0))
        .optional()?;
    let p = raw
        .and_then(|s| serde_json::from_str::<Preferences>(&s).ok())
        .filter(|p| p.validate().is_ok())
        .unwrap_or_default();
    Ok((db, p))
}
pub fn save(db: &Connection, p: &Preferences) -> Result<(), String> {
    p.validate()?;
    db.execute(
        "INSERT OR REPLACE INTO settings (id,json) VALUES (1,?1)",
        [serde_json::to_string(p).map_err(|e| e.to_string())?],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
pub fn slots(db: &Connection) -> Result<Vec<u32>, String> {
    let mut q = db
        .prepare("SELECT seed FROM soil WHERE seed NOT IN (SELECT seed FROM discarded) ORDER BY rowid DESC")
        .map_err(|e| e.to_string())?;
    let list = q
        .query_map([], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(list)
}
pub fn load_seed(db: &Connection, seed: u32) -> Result<Save, String> {
    let data: String = db
        .query_row(
            "SELECT json FROM soil WHERE seed=?1 AND seed NOT IN (SELECT seed FROM discarded)",
            [seed],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    decode(&data, seed)
}
pub fn decode(data: &str, seed: u32) -> Result<Save, String> {
    let mut w: Save = serde_json::from_str(data).map_err(|e| e.to_string())?;
    for region in &mut w.state.regions {
        if let Some(g) = &mut region.guild {
            for (i, m) in g.members.iter_mut().take(9).enumerate() {
                if m.retires == 0 {
                    m.retires = crate::guild::RETIRE[i];
                    m.gift = crate::guild::GIFTS[i].into()
                }
            }
        }
    }
    if w.ruleset_id == "fangcun" && w.ruleset_version == 1 && w.state.regions.len() == 6 {
        for (i, r) in w.state.regions.iter_mut().enumerate() {
            r.land.initialize(i);
            r.migrate_ranks();
        }
        w.ruleset_version = 2;
    }
    if w.ruleset_id == "fangcun" && w.ruleset_version == 2 {
        for region in &mut w.state.regions {
            region.migrate_society(w.tick);
        }
        w.ruleset_version = 3;
    }
    for region in &mut w.state.regions {
        region.aspirations()
    }
    if w.state.seed != seed || !w.compatible() || !w.state.valid() {
        return Err("存档不兼容，未覆盖原数据".into());
    }
    Ok(w)
}
pub fn read_world(db: &Connection) -> Result<Save, Box<dyn std::error::Error>> {
    resume(db, false, 7102)
}
pub fn resume(
    db: &Connection,
    fantasy: bool,
    first_seed: u32,
) -> Result<Save, Box<dyn std::error::Error>> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS worlds(id TEXT PRIMARY KEY,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS soil(seed INTEGER PRIMARY KEY,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS discarded(seed INTEGER PRIMARY KEY);
 CREATE TABLE IF NOT EXISTS checkpoints(id INTEGER PRIMARY KEY AUTOINCREMENT,seed INTEGER NOT NULL,tick INTEGER NOT NULL,label TEXT NOT NULL,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS current_soil(id INTEGER PRIMARY KEY,seed INTEGER NOT NULL);",
    )?;
    let active: Option<u32> = db
        .query_row("SELECT seed FROM current_soil WHERE id=1", [], |r| r.get(0))
        .optional()?;
    if let Some(seed) = active {
        let saved = load_seed(db, seed)?;
        if saved.state.fantasy() != fantasy {
            return Err("存档的世界观不匹配".into());
        }
        return Ok(saved);
    }
    if fantasy {
        return Ok(Save::new_campaign(first_seed, true));
    }
    let raw:Option<(String,String)>=db.query_row("SELECT id,json FROM worlds WHERE id IN ('qinglan-3','qinglan-2','qinglan-1') ORDER BY id DESC LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let mut save = Save::default();
    if let Some((key, content)) = raw {
        let old: crate::world::World<crate::qinglan::Qinglan> = serde_json::from_str(&content)?;
        if key != format!("qinglan-{}", old.ruleset_version)
            || old.ruleset_id != "qinglan"
            || !old.state.valid()
        {
            return Err("旧档损坏或不兼容".into());
        }
        save.tick = old.tick;
        save.state = crate::atlas::Realm::generate(7102, Some(old.state));
    } else if !cfg!(any(test, feature = "smoke")) {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .subsec_nanos();
        save.state = crate::atlas::Realm::generate(seed, None)
    }
    Ok(save)
}
pub fn save_world(db: &Connection, w: &Save) -> Result<(), String> {
    let result = || -> Result<(), Box<dyn std::error::Error>> {
        let tx = db.unchecked_transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO soil VALUES(?1,?2)",
            rusqlite::params![w.state.seed, serde_json::to_string(w)?],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO current_soil VALUES(1,?1)",
            [w.state.seed],
        )?;
        tx.commit()?;
        Ok(())
    };
    result().map_err(|e| e.to_string())
}
pub fn selected(db: &Connection) -> rusqlite::Result<bool> {
    Ok(db
        .query_row("SELECT fantasy FROM session WHERE id=1", [], |r| r.get(0))
        .optional()?
        .unwrap_or(false))
}
pub fn select(db: &Connection, fantasy: bool) -> Result<(), String> {
    db.execute("INSERT OR REPLACE INTO session VALUES(1,?1)", [fantasy])
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_campaigns() {
        let (a, _) = open(Path::new(":memory:")).unwrap();
        let (b, _) = open(Path::new(":memory:")).unwrap();
        let mut x = read_world(&a).unwrap();
        let mut y = resume(&b, true, 7102).unwrap();
        for _ in 0..50 {
            y.advance()
        }
        for _ in 0..12 {
            x.advance()
        }
        save_world(&a, &x).unwrap();
        save_world(&b, &y).unwrap();
        assert_eq!(x.state.seed, y.state.seed);
        select(&a, true).unwrap();
        assert!(selected(&a).unwrap());
        assert_eq!(resume(&b, true, 0).unwrap(), y);
        assert_eq!(read_world(&a).unwrap(), x);
        assert!(resume(&a, true, 0).is_err());
        let id = crate::checkpoint::keep(&b, &y, "手动").unwrap()[0].id;
        assert!(crate::checkpoint::restore(&a, &x, id).is_err());
    }
    #[test]
    fn world_round_trip() {
        let (db, _) = open(Path::new(":memory:")).unwrap();
        let mut w = read_world(&db).unwrap();
        w.advance();
        save_world(&db, &w).unwrap();
        assert_eq!(w, read_world(&db).unwrap());
        db.execute("UPDATE soil SET json='{}'", []).unwrap();
        assert!(read_world(&db).is_err());
    }
    #[test]
    fn legacy_resume_preserves_source() {
        let (db, _) = open(Path::new(":memory:")).unwrap();
        let mut old =
            serde_json::to_value(crate::world::World::<crate::qinglan::Qinglan>::default())
                .unwrap();
        read_world(&db).unwrap();
        old["tick"] = 431.into();
        old["ruleset_version"] = 1.into();
        old["state"].as_object_mut().unwrap().remove("events");
        for d in old["state"]["disciples"].as_array_mut().unwrap() {
            for key in ["progress", "level", "reason"] {
                d.as_object_mut().unwrap().remove(key);
            }
        }
        db.execute(
            "INSERT INTO worlds VALUES ('qinglan-1',?1)",
            [old.to_string()],
        )
        .unwrap();
        let mut resumed = read_world(&db).unwrap();
        assert_eq!(resumed.tick, 431);
        assert!(resumed.compatible());
        resumed.advance();
        save_world(&db, &resumed).unwrap();
        assert_eq!(read_world(&db).unwrap(), resumed);
        let original: String = db
            .query_row("SELECT json FROM worlds WHERE id='qinglan-1'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(original, old.to_string());
    }
    #[test]
    fn restore_preferences() {
        let path = std::env::temp_dir().join(format!("peaks-{}-prefs.sqlite", std::process::id()));
        let (db, mut p) = open(&path).unwrap();
        p.height = 24;
        p.monitor = "副屏".into();
        save(&db, &p).unwrap();
        drop(db);
        let (db, r) = open(&path).unwrap();
        assert_eq!(r, p);
        drop(db);
        std::fs::remove_file(path).unwrap()
    }
}
