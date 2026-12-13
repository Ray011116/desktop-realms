use super::*;
use crate::atlas::{Notice, Realm};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Watch {
    pub region: usize,
    pub uid: u32,
    pub name: String,
    pub home: String,
    pub since: u64,
    pub entries: VecDeque<Notice>,
    pub end: Option<String>,
}
impl Realm {
    pub fn watch(&mut self, region: usize, uid: u32, tick: u64) -> Result<(), String> {
        if let Some(i) = self
            .watches
            .iter()
            .position(|w| w.uid == uid && w.region == region)
        {
            self.watches.remove(i);
            return Ok(());
        }
        if self.watches.len() >= 12 {
            return Err("每界最多关注十二位，请先移除一个关注。".into());
        }
        let r = self.regions.get(region).ok_or("查无此地")?;
        let d = r
            .disciples
            .iter()
            .find(|d| d.life.uid == uid)
            .ok_or("此人已经离开")?;
        let entries = r
            .milestones
            .iter()
            .filter(|e| e.uid == uid)
            .take(24)
            .map(|e| Notice {
                region,
                tick: e.tick,
                text: e.text.clone(),
            })
            .collect();
        self.watches.push(Watch {
            region,
            uid,
            name: d.name.clone(),
            home: r.land.name.clone(),
            since: tick,
            entries,
            end: None,
        });
        Ok(())
    }
    pub fn collect_stories(&mut self, tick: u64) {
        for w in &mut self.watches {
            if w.end.is_some() {
                continue;
            }
            let r = &self.regions[w.region];
            if r.milestones.front().is_some_and(|e| e.tick == tick) {
                let n = r.milestones.iter().take_while(|e| e.tick == tick).count();
                for e in r.milestones.iter().take(n).rev().filter(|e| e.uid == w.uid) {
                    w.entries.push_front(Notice {
                        region: w.region,
                        tick,
                        text: e.text.clone(),
                    });
                }
                w.entries.truncate(36);
            }
            if tick.is_multiple_of(240) && !r.disciples.iter().any(|d| d.life.uid == w.uid) {
                w.end = Some(
                    if r.guild.is_some() {
                        "已退役"
                    } else if r.land.dormant() {
                        "山门离散"
                    } else {
                        "已故"
                    }
                    .into(),
                );
            }
        }
    }
}
#[test]
fn retains_one_life_in_a_slot() {
    let mut r = Realm::default();
    r.watch(0, 1, 0).unwrap();
    r.regions[0].succession(0, 240, false);
    r.collect_stories(240);
    let w = &r.watches[0];
    assert_eq!(w.end.as_deref(), Some("已故"));
    assert_eq!(w.entries.len(), 1);
    assert!(w.entries[0].text.contains("寿尽"));
    let mut restored: Realm = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert_eq!(restored.watches, r.watches);
    restored.watch(0, 1, 241).unwrap();
    assert!(restored.watches.is_empty());
}
