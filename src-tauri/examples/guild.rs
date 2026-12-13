//! Independent replay experiment. It never opens the desktop app's database.
#[path = "../src/guild.rs"]
mod guild;
#[path = "../src/world.rs"]
mod world;
use guild::*;
use world::World;
fn main() {
    let campaigns = [7102, 57, 901].map(|seed| {
        let mut w = World {
            state: Guild::new(seed),
            ..World::<Guild>::default()
        };
        assert!(w.compatible());
        let frames: Vec<_> = (0..104)
            .map(|_| {
                w.advance();
                w.state.clone()
            })
            .collect();
        serde_json::json!({"seed":seed,"weeks":frames})
    });
    let data = serde_json::json!({"campaigns":campaigns,"races":RACES,"names":NAMES,"jobs":JOBS,"advanced":ADVANCED,"alternate":SECOND_PATH,"quests":QUESTS});
    let page = include_str!("guild/page.html")
        .replace("__GUILD_DATA__", &data.to_string().replace('<', "\\u003c"));
    let path = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "guild.html".into());
    std::fs::write(path, page).expect("写出演示文件失败");
}
#[test]
fn careers_and_deterministic_resume() {
    for seed in 1..=100 {
        let mut a = World {
            state: Guild::new(seed),
            ..World::<Guild>::default()
        };
        for _ in 0..38 {
            a.advance()
        }
        let mut b: World<Guild> =
            serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        for _ in 0..66 {
            a.advance();
            b.advance();
            assert_eq!(a, b);
            assert!(a.state.pacts <= 5);
            if a.state.quest > 5 {
                assert_eq!(a.state.pacts, 5)
            }
            let mut p = a.state.party.clone();
            p.sort();
            p.dedup();
            assert_eq!(p.len(), 3);
            assert!(a
                .state
                .members
                .iter()
                .all(|m| m.second != Some(m.primary) && m.second.is_some() == m.mentor.is_some()));
        }
        assert!(a.state.members.iter().any(|m| m.second.is_some()));
    }
}
