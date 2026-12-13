//! Fantasy uses the existing location, actor, camera and journal contracts.
//! The guild owns the simulation. Cultivation tasks never run in these regions.
use super::*;
use crate::{
    atlas::Realm,
    guild::{Guild, JOBS, QUESTS, RACES},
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
            let job = m.job();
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
                moments.push((i, format!("由{}进阶为{}。", JOBS[m.primary], m.job())));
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
        for (pos, &i) in g.party.iter().enumerate() {
            for &j in &g.party[..pos] {
                if g.pairs[i][j] == 3 {
                    moments.push((i, format!("与{}三度同行，结为默契搭档。", g.names[j])));
                    moments.push((j, format!("与{}三度同行，结为默契搭档。", g.names[i])));
                }
            }
        }
        for (i, text) in moments {
            let path = &mut self.disciples[i].life.path;
            if path.len() >= 20 {
                path.remove(0);
            }
            path.push(text.clone());
            self.mark(tick, i, self.land.coord(1), text);
        }
        if tick.is_multiple_of(240) {
            self.turn_year(tick)
        }
        self.guild.as_mut().unwrap().prepare(tick / 20 + 1);
        self.dispatch(tick);
        Some((report, historic))
    }
    fn turn_year(&mut self, tick: u64) {
        for i in 0..9 {
            self.disciples[i].life.age += 1;
            let d = &self.disciples[i];
            let g = self.guild.as_mut().unwrap();
            if d.life.age < g.members[i].retires {
                continue;
            }
            let id = self.next_id;
            self.next_id += 1;
            let mut name = alias(self.land.seed, id);
            if g.names.contains(&name) {
                name.push_str(&format!("·{id}"))
            }
            let last = d.name.clone();
            let old = &g.members[i];
            let mut rookie = crate::guild::Member::rookie(i, old.primary);
            rookie.experience = (old.experience / 12).min(8);
            g.alumni.push_front(crate::guild::Veteran {
                uid: d.life.uid,
                name: last.clone(),
                years: d.life.age,
                job: d.life.office.clone(),
                runs: old.runs,
                heir: name.clone(),
                tick,
            });
            g.alumni.truncate(64);
            g.names[i].clone_from(&name);
            g.members[i] = rookie;
            g.pairs[i] = [0; 9];
            for (j, peer) in g.members.iter_mut().enumerate() {
                g.pairs[j][i] = 0;
                if peer.mentor == Some(i) {
                    peer.mentor = None
                }
            }
            let site = self.land.coord(1);
            let msg = format!("{} 岁退役，将冒险手札交给{name}。", d.life.age);
            self.mark(tick, i, site, msg);
            let mut next = Disciple::new(&name, site, Task::练习);
            next.life = evolution::Life::new(self.land.seed, id, false);
            next.life.nature = RACES[i].into();
            next.life.age = 18;
            next.life.relic = format!("{}的冒险手札", last);
            self.disciples[i] = next;
            self.mark(tick, i, site, format!("接过{last}的手札，加入公会。"));
        }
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
#[test]
fn retirement_keeps_old_history_and_resets_social_ties() {
    let mut w = Save::new_campaign(411, true);
    w.state.watch(0, 1, 0).unwrap();
    w.state.regions[0].disciples[0].life.age = 71;
    for _ in 0..240 {
        w.advance()
    }
    let r = &w.state.regions[0];
    assert_eq!(w.state.watches[0].end.as_deref(), Some("已退役"));
    assert_eq!(r.disciples[0].life.uid, 10);
    assert_eq!(r.guild.as_ref().unwrap().pairs[0], [0; 9]);
    assert_eq!(
        r.guild.as_ref().unwrap().alumni[0].heir,
        r.disciples[0].name
    );
    assert!(w.state.watches[0].entries[0].text.contains("退役"));
}
