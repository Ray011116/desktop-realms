use super::*;

/// Installed saves are never advanced on disk. An explicit local path enables this check.
#[test]
fn installed_upgrade_readonly() {
    let Some(path) = std::env::var_os("REALMS_UPGRADE_FIXTURES") else {
        return;
    };
    for (name, fantasy) in [("peaks.sqlite3", false), ("starbridge.sqlite3", true)] {
        let db = rusqlite::Connection::open_with_flags(
            std::path::Path::new(&path).join(name),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let mut q = db
            .prepare("SELECT seed,json FROM soil UNION ALL SELECT seed,json FROM checkpoints")
            .unwrap();
        let rows = q
            .query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?)))
            .unwrap();
        let mut count = 0;
        for row in rows {
            let (seed, json) = row.unwrap();
            let mut w = store::decode(&json, seed).unwrap();
            assert_eq!(w.state.fantasy(), fantasy);
            for _ in 0..2400 {
                w.advance()
            }
            let updated = serde_json::to_string(&w).unwrap();
            let mut b = store::decode(&updated, seed).unwrap();
            for _ in 0..240 {
                w.advance();
                b.advance()
            }
            assert_eq!(w, b);
            count += 1
        }
        println!("{name}: {count} installed slots and checkpoints upgraded in memory");
    }
}
#[test]
fn two_worlds_bounded_archive_and_replay() {
    for star in [false, true] {
        let mut w = Save::new_campaign(7102, star);
        w.state.watch(0, 1, 0).unwrap();
        let mut size = 0;
        for t in 1..=240 * 400 {
            w.advance();
            if t % 240 == 0 {
                assert!(w.state.valid())
            }
            if t % 24000 == 0 {
                let encoded = serde_json::to_string(&w).unwrap();
                size = encoded.len();
                assert!(size < 3_000_000);
                w = store::decode(&encoded, 7102).unwrap();
            }
        }
        let ta = std::time::Instant::now();
        for _ in 0..24000 {
            w.advance()
        }
        let elapsed = ta.elapsed();
        println!("fantasy={star}, 400y bytes={size}, extra 100y elapsed={elapsed:?}, issues={}, profiles={}",w.state.book.issues.len(),w.state.book.retired.len());
        assert!(w.state.watches[0].end.is_some());
        let mut b = store::decode(&serde_json::to_string(&w).unwrap(), 7102).unwrap();
        for _ in 0..999 {
            w.advance();
            b.advance()
        }
        assert_eq!(w, b)
    }
}
