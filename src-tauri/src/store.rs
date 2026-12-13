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
    let raw: Option<String> = db
        .query_row("SELECT json FROM worlds WHERE id='qinglan-1'", [], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(raw) = raw else {
        return Ok(Save::default());
    };
    let world: Save = serde_json::from_str(&raw)?;
    if !world.compatible() {
        return Err("青岚山存档版本不兼容，已保留原存档".into());
    }
    Ok(world)
}
pub fn save_world(db: &Connection, w: &Save) -> Result<(), String> {
    db.execute(
        "INSERT OR REPLACE INTO worlds (id,json) VALUES ('qinglan-1',?1)",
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
