//! World management is only queried on demand. Trashed worlds keep their checkpoints.
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
#[derive(Serialize)]
pub struct Record {
    seed: u32,
    tick: i64,
    name: String,
    watches: u32,
    points: u32,
    trashed: bool,
}
pub fn discarded(db: &Connection, seed: u32) -> Result<bool, String> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM discarded WHERE seed=?1)",
        [seed],
        |r| r.get(0),
    )
    .map_err(|e| e.to_string())
}
pub fn manage(
    db: &Connection,
    current: u32,
    operation: &str,
    seeds: &[u32],
) -> Result<Vec<Record>, String> {
    fn execute(
        db: &Connection,
        current: u32,
        op: &str,
        seeds: &[u32],
    ) -> Result<Vec<Record>, Box<dyn std::error::Error>> {
        let tx = db.unchecked_transaction()?;
        let saved: Option<u32> = tx
            .query_row("SELECT seed FROM current_soil WHERE id=1", [], |r| r.get(0))
            .optional()?;
        if saved != Some(current) {
            return Err("当前世界已切换，请重新打开管理页".into());
        }
        if (op == "list") != seeds.is_empty() {
            return Err("请先选择世界".into());
        }
        for &seed in seeds {
            if seed == current {
                return Err("请先切换到要保留的世界".into());
            }
            let changed = match op {
                "trash" => tx.execute(
                    "INSERT OR IGNORE INTO discarded SELECT seed FROM soil WHERE seed=?1",
                    [seed],
                )?,
                "recover" => tx.execute("DELETE FROM discarded WHERE seed=?1", [seed])?,
                "purge" => {
                    if tx.execute("DELETE FROM discarded WHERE seed=?1", [seed])? != 1 {
                        return Err("只能彻底删除回收站里的世界".into());
                    }
                    tx.execute("DELETE FROM checkpoints WHERE seed=?1", [seed])?;
                    tx.execute("DELETE FROM soil WHERE seed=?1", [seed])?
                }
                _ => return Err("未知操作".into()),
            };
            if changed != 1 {
                return Err("列表有变化，请重新选择".into());
            }
        }
        let rows = {
            let mut q=tx.prepare("SELECT s.seed,json_extract(s.json,'$.tick'),json_extract(s.json,'$.state.regions[0].land.name'),coalesce(json_array_length(s.json,'$.state.watches'),0),(SELECT count(*) FROM checkpoints c WHERE c.seed=s.seed), d.seed IS NOT NULL FROM soil s LEFT JOIN discarded d USING(seed) ORDER BY s.seed=?1 DESC,2 DESC,s.seed")?;
            let records = q
                .query_map([current], |r| {
                    Ok(Record {
                        seed: r.get(0)?,
                        tick: r.get(1)?,
                        name: r.get(2)?,
                        watches: r.get(3)?,
                        points: r.get(4)?,
                        trashed: r.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            records
        };
        tx.commit()?;
        Ok(rows)
    }
    execute(db, current, operation, seeds).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{checkpoint, store, Save};
    #[test]
    fn reversible_atomic_batches() {
        for fantasy in [true, false] {
            let (db, _) = store::open(std::path::Path::new(":memory:")).unwrap();
            store::resume(&db, fantasy, 0).unwrap();
            for seed in [0, u32::MAX, 7102] {
                let w = Save::new_campaign(seed, fantasy);
                store::save_world(&db, &w).unwrap();
                checkpoint::keep(&db, &w, "手动").unwrap();
            }
            let run = |op, seeds: &[u32]| manage(&db, 7102, op, seeds);
            assert!(run("trash", &[0, 7102]).is_err());
            assert!(manage(&db, 0, "trash", &[7102]).is_err());
            assert!(run("purge", &[0]).is_err());
            assert_eq!(store::slots(&db).unwrap().len(), 3);
            let list = run("trash", &[0, u32::MAX]).unwrap();
            assert_eq!(list.iter().filter(|r| r.trashed).count(), 2);
            assert_eq!(store::slots(&db).unwrap(), vec![7102]);
            assert!(store::load_seed(&db, 0).is_err());
            assert!(run("purge", &[0, 0]).is_err());
            run("recover", &[0]).unwrap();
            assert_eq!(
                store::load_seed(&db, 0).unwrap(),
                Save::new_campaign(0, fantasy)
            );
            assert_eq!(checkpoint::list(&db, 0).unwrap().len(), 1);
            assert_eq!(run("purge", &[u32::MAX]).unwrap().len(), 2);
            assert!(checkpoint::list(&db, u32::MAX).unwrap().is_empty());
            assert_eq!(store::resume(&db, fantasy, 0).unwrap().state.seed, 7102);
        }
    }
}
