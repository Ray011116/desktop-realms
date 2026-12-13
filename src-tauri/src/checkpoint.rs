//! Bounded, seed-local save points. A restore always keeps a separate way back.
use super::{store, Save};
use rusqlite::{params, Connection};
use serde::Serialize;
#[derive(Clone, Serialize, PartialEq)]
pub struct Point {
    pub id: u32,
    pub tick: i64,
    pub label: String,
}
pub fn list(db: &Connection, seed: u32) -> Result<Vec<Point>, String> {
    let mut q = db
        .prepare("SELECT id,tick,label FROM checkpoints WHERE seed=?1 ORDER BY id DESC")
        .map_err(|e| e.to_string())?;
    let rows = q
        .query_map([seed], |r| {
            Ok(Point {
                id: r.get(0)?,
                tick: r.get(1)?,
                label: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}
pub fn keep(db: &Connection, world: &Save, label: &str) -> Result<Vec<Point>, String> {
    let seed = world.state.seed;
    let content = serde_json::to_string(world).map_err(|e| e.to_string())?;
    let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO checkpoints(seed,tick,label,json) VALUES(?1,?2,?3,?4)",
        params![
            seed,
            i64::try_from(world.tick).map_err(|_| "超出留档步数上限")?,
            label,
            content
        ],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM checkpoints WHERE seed=?1 AND label=?2 AND id NOT IN (SELECT id FROM checkpoints WHERE seed=?1 AND label=?2 ORDER BY id DESC LIMIT 4)",params![seed,label]).map_err(|e|e.to_string())?;
    let result = list(&tx, seed)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(result)
}
pub fn restore(db: &Connection, current: &Save, id: u32) -> Result<(Save, Vec<Point>), String> {
    let seed = current.state.seed;
    let data: String = db
        .query_row(
            "SELECT json FROM checkpoints WHERE seed=?1 AND id=?2",
            params![seed, id],
            |r| r.get(0),
        )
        .map_err(|_| "留档已过期或不属于此世界")?;
    let saved = store::decode(&data, seed)?;
    let points = keep(db, current, "恢复前")?;
    store::save_world(db, &saved)?;
    Ok((saved, points))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_rolling_history_and_reversible_restore() {
        let (db, _) = store::open(std::path::Path::new(":memory:")).unwrap();
        let mut a = store::read_world(&db).unwrap();
        let archived = a.clone();
        let id = keep(&db, &a, "手动").unwrap()[0].id;
        for _ in 0..6 {
            a.advance();
            keep(&db, &a, "推演前").unwrap();
        }
        assert_eq!(list(&db, 7102).unwrap().len(), 5);
        let mut foreign = a.clone();
        foreign.state.seed = 9;
        assert!(restore(&db, &foreign, id).is_err());
        let (_, points) = restore(&db, &a, id).unwrap();
        assert_eq!(store::read_world(&db).unwrap(), archived);
        restore(&db, &archived, points[0].id).unwrap();
        assert_eq!(store::read_world(&db).unwrap(), a);
        db.execute("UPDATE checkpoints SET json='{}' WHERE id=?1", [id])
            .unwrap();
        assert!(restore(&db, &a, id).is_err());
        assert_eq!(store::read_world(&db).unwrap(), a);
    }
}
