//! Fantasy uses the existing location, actor, camera and journal contracts.
//! The guild owns the simulation. Cultivation tasks never run in these regions.
use super::*;
use crate::{
    atlas::Realm,
    guild::{Guild, ADVANCED, JOBS, QUESTS, RACES},
    Save,
};
const TOWNS: [(&str, &str, &str); 6] = [
    ("王都", "冠城", "钟楼"),
    ("森庭", "林庭", "月树"),
    ("矿堡", "铁垒", "熔炉"),
    ("花都", "花街", "舞台"),
    ("夜港", "夜港", "灯塔"),
    ("龙岭", "龙巢", "祭坛"),
];
impl Save {
    pub fn new_campaign(seed: u32, fantasy: bool) -> Self {
        let mut state = Realm::generate(seed, None);
        if fantasy {
            for (i, r) in state.regions.iter_mut().enumerate() {
                r.open_guild(i)
            }
        }
        Self {
            ruleset_id: state.identity().into(),
            ruleset_version: Realm::VERSION,
            tick: 0,
            state,
        }
    }
}
impl Qinglan {
    fn open_guild(&mut self, index: usize) {
        let (kind, suffix, landmark) = TOWNS[index];
        let l = &mut self.land;
        let seed = l.seed;
        let head = [
            "晨", "霜", "金", "潮", "绯", "雾", "银", "岚", "琥", "暮", "雪", "青",
        ];
        l.name = format!("{}{}", head[roll(seed, 10) as usize % head.len()], suffix);
        l.kind = kind.into();
        l.owner = Some(index);
        l.policy = "均衡".into();
        l.population = 110 + roll(seed, 87) % 620;
        for (i, s) in l.sites.iter_mut().enumerate() {
            s.name = ["旅店", "公会", "集市", landmark, "工坊", "驿门"][i].into();
            s.x = [52, 164, 262, 354, 460, 570][i] + (roll(seed, 30 + i as u64) % 23) as i32 - 11;
            s.kind = ["inn", "guild", "market", "monument", "shop", "gate"][i].into();
        }
        self.chief = 0;
        self.disciples.clear();
        self.next_id = 10;
        let mut g = Guild::new(seed);
        g.prepare(1);
        for i in 0..9 {
            let id = i as u32 + 1;
            let name = alias(seed, id);
            g.names[i].clone_from(&name);
            let mut d = Disciple::new(&name, l.coord(i % 6), Task::集结);
            d.life = evolution::Life::new(seed, id, false);
            d.life.age = 18 + roll(seed, 102 + i as u64) % 22;
            d.life.nature = RACES[i].into();
            self.disciples.push(d)
        }
        self.guild = Some(g);
        self.dispatch(0);
    }
    pub(super) fn guild_valid(&self, g: &Guild) -> bool {
        self.land.sites.len() == 6
            && self.disciples.len() == 9
            && g.members.len() == 9
            && g.names.len() == 9
            && g.party.len() == 3
            && g.party.iter().all(|&i| i < 9)
            && g.quest < QUESTS.len()
            && g.pacts <= 5
            && g.members.iter().all(|m| {
                m.primary < 6 && m.second.is_none_or(|i| i < 6) && m.mentor.is_none_or(|i| i < 9)
            })
    }
    fn dispatch(&mut self, tick: u64) {
        let g = self.guild.as_ref().unwrap();
        let l = &mut self.land;
        l.renown = g.renown.min(100) as i32;
        let q = QUESTS[g.quest];
        for (i, d) in self.disciples.iter_mut().enumerate() {
            let m = &g.members[i];
            let job = if m.experience >= 18 {
                ADVANCED[m.primary]
            } else {
                JOBS[m.primary]
            };
            d.life.office = match m.second {
                Some(c) => format!("{job} · {}", JOBS[c]),
                None => job.into(),
            };
            d.life.duty = m.primary;
            d.life.merit = m.experience;
            d.energy = 5 - m.fatigue as u8;
            let (task, reason) = if let Some(slot) = g.party.iter().position(|&j| i == j) {
                (
                    Task::集结,
                    format!(
                        "{} · {}",
                        q.0,
                        if slot == 2 {
                            "协助队友"
                        } else {
                            "响应公会征召"
                        }
                    ),
                )
            } else if m.fatigue >= 2 {
                (Task::休整, "在旅店恢复体力。".into())
            } else if (tick / 20 + i as u64).is_multiple_of(3) {
                (Task::采购, "为下次出行备货。".into())
            } else {
                (Task::练习, format!("研习{job}技艺。"))
            };
            d.set(task, i, &reason, l);
        }
    }
    fn expedition(&mut self, tick: u64) -> Option<(String, bool)> {
        let phase = tick % 20;
        let g = self.guild.as_mut().unwrap();
        if phase == 6 || phase == 16 {
            for &i in &g.party {
                let d = &mut self.disciples[i];
                d.task = if phase == 6 {
                    Task::出发
                } else {
                    Task::归队
                };
                d.origin = Some(d.x);
                d.target = d.task.at(&self.land) + i as i32 * 4 - 12;
            }
        }
        for d in &mut self.disciples {
            d.x += (d.target - d.x).clamp(-8, 8)
        }
        if phase != 0 {
            return None;
        }
        let quest = QUESTS[g.quest].0;
        let before = g.members.clone();
        let pact = g.pacts;
        g.finish();
        let result = if g.success { "完成" } else { "未完成" };
        let team = g
            .party
            .iter()
            .map(|&i| g.names[i].as_str())
            .collect::<Vec<_>>()
            .join("、");
        let mut report = format!("{team}{result}「{quest}」。");
        let mut moments = vec![];
        for &i in &g.party {
            let d = &mut self.disciples[i];
            let m = &g.members[i];
            let record = format!(
                "{result}「{quest}」，经验 +{}。",
                m.experience - before[i].experience
            );
            self.events.push_front(Event {
                tick,
                who: i,
                uid: d.life.uid,
                actor: d.name.clone(),
                site: self.land.coord(5),
                text: record,
                milestone: false,
            });
            if before[i].experience < 18 && m.experience >= 18 {
                moments.push((
                    i,
                    format!("由{}进阶为{}。", JOBS[m.primary], ADVANCED[m.primary]),
                ));
            }
            if before[i].second != m.second {
                let teacher = g.names[m.mentor.unwrap()].clone();
                d.life.master.clone_from(&teacher);
                moments.push((
                    i,
                    format!("师从{teacher}，兼修{}。", JOBS[m.second.unwrap()]),
                ));
            }
            if g.pacts > pact {
                moments.push((i, format!("取得第{}重龙盟。", g.pacts)))
            }
        }
        self.events.truncate(60);
        let historic = !g.changes.is_empty();
        if historic {
            report.push_str(&g.changes.join(" "))
        }
        g.prepare(tick / 20 + 1);
        for (i, text) in moments {
            self.disciples[i].life.path.push(text.clone());
            self.mark(tick, i, self.land.coord(1), text);
        }
        self.dispatch(tick);
        Some((report, historic))
    }
}
fn alias(seed: u32, id: u32) -> String {
    let a = [
        "莉", "塔", "菲", "莱", "诺", "温", "夜", "艾", "千", "露", "索", "利", "罗", "羽", "苍",
        "焰",
    ];
    let b = [
        "娜", "恩", "亚", "雅", "弥", "安", "罗", "羽", "尔", "音", "莎", "月", "洛", "弦", "枫",
        "岚",
    ];
    format!(
        "{}{}",
        a[(seed.wrapping_add(id) as usize) % 16],
        b[(roll(seed, id as u64 + 77) % 16) as usize]
    )
}
impl Realm {
    pub fn fantasy(&self) -> bool {
        self.regions.first().is_some_and(|r| r.guild.is_some())
    }
    pub fn advance_guilds(&mut self, tick: u64) {
        for i in 0..self.regions.len() {
            if let Some((text, historic)) = self.regions[i].expedition(tick) {
                if historic {
                    self.record(tick, i, text)
                } else {
                    self.note(tick, i, text)
                }
            }
        }
        if !self.watches.is_empty() {
            self.collect_stories(tick)
        }
    }
}
#[test]
fn campaigns_replay_identically() {
    let mut a = Save::new_campaign(891, true);
    assert!(a.compatible() && a.state.valid());
    for _ in 0..77 {
        a.advance()
    }
    let mut b: Save = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    for _ in 0..2000 {
        a.advance();
        b.advance()
    }
    assert_eq!(a, b);
    assert_eq!(
        a.state.regions[0]
            .guild
            .as_ref()
            .unwrap()
            .members
            .iter()
            .map(|m| m.runs)
            .sum::<u32>(),
        309
    );
    assert!(!a.state.history.is_empty());
}
