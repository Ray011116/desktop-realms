use crate::desktop::Preferences;
use crate::Save;
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

pub fn open(path: &Path) -> Result<(Connection, Preferences), Box<dyn std::error::Error>> {
    let db = Connection::open(path)?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS settings (id INTEGER PRIMARY KEY CHECK (id=1), json TEXT NOT NULL);")?;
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
pub fn read_world(db: &Connection) -> Result<Save, Box<dyn std::error::Error>> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS worlds (id TEXT PRIMARY KEY, json TEXT NOT NULL);",
    )?;
    // Keep the original alpha.1/2 row intact. A damaged new row must never silently fall back.
    let raw: Option<(String,String)> = db
        .query_row("SELECT id,json FROM worlds WHERE id IN ('qinglan-3','qinglan-2','qinglan-1') ORDER BY id DESC LIMIT 1", [], |r| {
            Ok((r.get(0)?,r.get(1)?))
        })
        .optional()?;
    let Some((key, raw)) = raw else {
        return Ok(Save::default());
    };
    let mut world: Save = serde_json::from_str(&raw)?;
    if key != format!("qinglan-{}", world.ruleset_version) {
        return Err("存档版本与槽位不匹配".into());
    }
    if matches!(world.ruleset_version, 1 | 2) && world.ruleset_id == "qinglan" {
        world.ruleset_version = 3;
    }
    if !world.compatible() {
        return Err("青岚山存档版本不兼容，已保留原存档".into());
    }
    Ok(world)
}
pub fn save_world(db: &Connection, w: &Save) -> Result<(), String> {
    db.execute(
        "INSERT OR REPLACE INTO worlds (id,json) VALUES ('qinglan-3',?1)",
        [serde_json::to_string(w).map_err(|e| e.to_string())?],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_round_trip() {
        let (db, _) = open(Path::new(":memory:")).unwrap();
        let mut w = read_world(&db).unwrap();
        w.advance();
        save_world(&db, &w).unwrap();
        assert_eq!(w, read_world(&db).unwrap());
        db.execute("UPDATE worlds SET json='{}'", []).unwrap();
        assert!(read_world(&db).is_err());
    }
    #[test]
    fn legacy_resume_preserves_source() {
        let (db, _) = open(Path::new(":memory:")).unwrap();
        let mut old = serde_json::to_value(read_world(&db).unwrap()).unwrap();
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
