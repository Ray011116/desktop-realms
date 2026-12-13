//! Fantasy uses the existing location, actor, camera and journal contracts.
//! The guild owns the simulation. Cultivation tasks never run in these regions.
use super::*;
use crate::{
    atlas::Realm,
    guild::{Guild, JOBS, QUESTS, RACES},
    Save,
};
const TOWNS: [(&str, &str, &str); 9] = [
    ("王都", "冠城", "钟楼"),
    ("森庭", "林庭", "月树"),
    ("矿堡", "铁垒", "熔炉"),
    ("花都", "花街", "舞台"),
    ("夜港", "夜港", "灯塔"),
    ("龙岭", "龙巢", "祭坛"),
    ("云海", "空港", "浮舟"),
    ("金枝岛", "金枝岛", "神木"),
    ("星门", "星门", "星盘"),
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
        self.aspirations();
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
        let mut groups = [0; 6];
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
                        if d.life.wish.route == g.quest {
                            "主动请缨，践行心愿"
                        } else if slot == 2 {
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
            if let Some(pos) = g.party.iter().position(|&j| i == j) {
                d.target = l.coord(1) + 22 * (pos as i32 - 1);
            } else {
                let site = match task {
                    Task::休整 => 0,
                    Task::采购 => 2,
                    _ if i % 2 == 0 => 4,
                    _ => 3,
                };
                d.target = l.coord(site) + [-20, 0, 20, -36, 36, 52][groups[site]];
                groups[site] += 1;
            }
        }
    }
    fn expedition(&mut self, tick: u64) -> Option<(String, bool, bool)> {
        let social = if tick.is_multiple_of(20) {
            self.team_bonus()
        } else {
            0
        };
        let phase = tick % 20;
        let g = self.guild.as_mut().unwrap();
        for d in &mut self.disciples {
            let speed = match d.task {
                Task::集结 => 100,
                Task::出发 | Task::归队 => 64,
                _ => 18,
            };
            d.x += (d.target - d.x).clamp(-speed, speed);
        }
        if phase == 5 || phase == 13 {
            for (slot, &i) in g.party.iter().enumerate() {
                let d = &mut self.disciples[i];
                d.task = if phase == 5 {
                    Task::出发
                } else {
                    Task::归队
                };
                d.origin = Some(d.x);
                d.target = d.task.at(&self.land) + 22 * (slot as i32 - 1);
            }
        }
        if phase != 0 {
            return None;
        }
        let quest = QUESTS[g.quest].0;
        let mission = g.quest;
        let before = g.members.clone();
        let pact = g.pacts;
        let affinity = match self.land.kind.as_str() {
            "王都" => 0,
            "森庭" => 1,
            "矿堡" => 2,
            "花都" => 3,
            "夜港" => 4,
            "龙岭" => 5,
            "云海" => 6,
            "金枝岛" => 7,
            _ => 8,
        };
        g.bonus =
            if affinity == g.quest { 9 } else { 0 } + u32::from(self.land.sites[1].tier - 1) * 2;
        g.social = social;
        g.finish();
        let participants = g.party.clone();
        let success = g.success;
        let old = g.danger;
        if g.quest == 4 && g.success {
            g.danger = g.danger.saturating_sub(4)
        }
        if !g.success {
            g.danger = (g.danger + 1).min(10)
        }
        let siege = old < 7 && g.danger >= 7;
        if siege {
            g.changes.push("魔兽逼近，公会优先处理兽患。".into())
        }
        if old >= 7 && g.danger < 7 {
            g.changes.push("魔兽退去，商道重新开放。".into())
        }
        if g.success && g.quest == 3 {
            self.land.population = (self.land.population + 3).min(2000)
        }
        if tick.is_multiple_of(240) {
            let cost = 5 + self.land.population / 120;
            g.gold = g.gold.saturating_sub(cost);
            if g.danger >= 7 || g.gold == 0 {
                self.land.population = self.land.population.saturating_sub(25).max(18)
            } else if g.gold >= 45 {
                if let Some(s) = self
                    .land
                    .sites
                    .iter_mut()
                    .filter(|s| s.tier < 3)
                    .min_by_key(|s| s.tier)
                {
                    s.tier += 1;
                    s.built = tick;
                    g.gold -= 18;
                    g.changes
                        .push(format!("花费十八金将{}扩建至{}阶。", s.name, s.tier));
                }
            }
        }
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
            let mentor = g.members[i].mentor.map(|j| self.disciples[j].life.uid);
            let d = &mut self.disciples[i];
            let m = &g.members[i];
            if g.success && g.quest == d.life.wish.route {
                if let Some(msg) =
                    d.life
                        .wish
                        .record(self.land.seed, d.life.uid, true, &d.life.nature)
                {
                    moments.push((i, msg, None))
                }
            }
            let record = format!(
                "{result}「{quest}」，经验 +{}。",
                m.experience - before[i].experience
            );
            self.events.push_front(Event {
                cue: None,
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
                    format!("由{}进阶为{}。", JOBS[m.primary], m.job()),
                    Some(air::Cue::进阶),
                ));
            }
            if before[i].second != m.second {
                let teacher = g.names[m.mentor.unwrap()].clone();
                d.life.mentor = mentor.unwrap();
                d.life.master.clone_from(&teacher);
                moments.push((
                    i,
                    format!("师从{teacher}，兼修{}。", JOBS[m.second.unwrap()]),
                    Some(air::Cue::兼修),
                ));
            }
            if g.pacts > pact {
                moments.push((
                    i,
                    format!("取得第{}重龙盟。", g.pacts),
                    Some(air::Cue::龙盟),
                ))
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
                    moments.push((i, format!("与{}三度同行，结为默契搭档。", g.names[j]), None));
                    moments.push((j, format!("与{}三度同行，结为默契搭档。", g.names[i]), None));
                }
            }
        }
        for (i, text, cue) in moments {
            let path = &mut self.disciples[i].life.path;
            if path.len() >= 20 {
                path.remove(0);
            }
            path.push(text.clone());
            self.mark(tick, i, self.land.coord(1), text);
            if let Some(c) = cue {
                self.highlight(c)
            }
        }
        self.fellowship(tick, &participants, success);
        self.aftermath(tick, &participants, mission, success);
        if tick.is_multiple_of(240) {
            self.turn_year(tick)
        }
        self.aspirations();
        let retry = self.retry(tick);
        let interests = std::array::from_fn(|i| self.disciples[i].life.wish.route);
        let drive =
            std::array::from_fn(|i| match self.disciples[i].life.wish.temperament.as_str() {
                "果敢" => 16,
                "热忱" => 13,
                "博学" => 10,
                _ => 7,
            });
        self.guild
            .as_mut()
            .unwrap()
            .volunteer(tick / 20 + 1, &interests, &drive, retry);
        self.dispatch(tick);
        Some((report, historic, siege))
    }
    fn turn_year(&mut self, tick: u64) {
        for i in 0..9 {
            self.disciples[i].life.age += 1;
            if self.disciples[i].life.age < self.guild.as_ref().unwrap().members[i].retires {
                continue;
            }
            let house = self.successor_house(i);
            self.end_tale(self.disciples[i].life.uid, tick);
            let d = &self.disciples[i];
            let g = self.guild.as_mut().unwrap();
            let id = self.next_id;
            self.next_id += 1;
            let mut name = alias(self.land.seed, id);
            if g.names.contains(&name) {
                name.push_str(&format!("·{id}"))
            }
            let last = d.name.clone();
            let old = &g.members[i];
            let mut rookie = crate::guild::Member::rookie(i, old.primary);
            rookie.experience = (old.experience / 12 + u32::from(house.guardian != 0)).min(8);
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
            self.forget(d.life.uid);
            self.mark(tick, i, site, msg);
            let mut next = Disciple::new(&name, site, Task::练习);
            next.life = evolution::Life::new(self.land.seed, id, false);
            next.life.nature = RACES[i].into();
            next.life.age = 18;
            next.life.house = house;
            next.life.relic = format!("{}的冒险手札", last);
            self.disciples[i] = next;
            self.mark(tick, i, site, format!("接过{last}的手札，加入公会。"));
            self.highlight(air::Cue::传承);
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
            if let Some((text, historic, siege)) = self.regions[i].expedition(tick) {
                if historic {
                    self.record(tick, i, text);
                    if siege {
                        self.regions[i].highlight(air::Cue::兽患)
                    }
                } else {
                    self.note(tick, i, text)
                }
            }
        }
        if tick.is_multiple_of(240) {
            self.diplomacy(tick);
            let next = self.regions.len();
            if next < TOWNS.len() {
                if let Some(source) = self
                    .regions
                    .iter()
                    .find(|r| r.guild.as_ref().unwrap().pacts == 5)
                {
                    let mut r =
                        Qinglan::generate(Land::new(roll(self.seed, 920 + next as u64), 0, false));
                    r.open_guild(next);
                    r.land.since = tick;
                    let msg = format!(
                        "{}取得五重龙盟，开辟通向{}的航路。",
                        source.land.name, r.land.name
                    );
                    self.regions.push(r);
                    self.record(tick, next, msg);
                    self.regions[next].highlight(air::Cue::新航路)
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
impl Realm {
    pub fn intervene(
        &mut self,
        tick: u64,
        index: usize,
        role: &str,
        school: Option<usize>,
        cmd: &str,
        uid: Option<u32>,
    ) -> Result<(), String> {
        let r = &mut self.regions[index];
        let g = r.guild.as_mut().ok_or("该地区没有公会")?;
        let mut hero = None;
        let msg = match (role, cmd) {
            ("会长", _) if school != Some(index) => return Err("只能管理任职公会".into()),
            ("会长", "均衡" | "休养" | "育新" | "远征") => {
                g.focus = match cmd {
                    "休养" => 1,
                    "育新" => 2,
                    "远征" => 3,
                    _ => 0,
                };
                r.land.policy = cmd.into();
                format!("会长改定方针为{cmd}。")
            }
            ("会长", "巡防") if g.danger == 0 => return Err("当下没有兽患".into()),
            ("会长", "巡防") if g.gold < 6 => return Err("巡防需要六金".into()),
            ("会长", "巡防") => {
                g.danger = g.danger.saturating_sub(3);
                g.gold -= 6;
                "花费六金巡防，兽患降低。".into()
            }
            ("会长", "扩建") => {
                if g.gold < 18 {
                    return Err("扩建需要十八金".into());
                }
                let site = r
                    .land
                    .sites
                    .iter_mut()
                    .filter(|s| s.tier < 3)
                    .min_by_key(|s| s.tier)
                    .ok_or("已全部建至三阶")?;
                site.tier += 1;
                site.built = tick;
                g.gold -= 18;
                format!("会长花费十八金扩建{}至{}阶。", site.name, site.tier)
            }
            ("造物主", "赐金") => {
                g.gold += 15;
                "公库获赐十五金。".into()
            }
            ("造物主", "星谕") => {
                if g.omen {
                    return Err("公会正在等候下一次星谕委托".into());
                }
                g.omen = true;
                "下月将收到古龙或新航路的特别委托。".into()
            }
            ("造物主", "赐福") => {
                let i = r
                    .disciples
                    .iter()
                    .position(|d| Some(d.life.uid) == uid)
                    .ok_or("请重新选择冒险者")?;
                hero = Some(i);
                let m = &mut g.members[i];
                m.fatigue = 0;
                let former = m.job();
                m.experience += 6;
                let msg = if former != m.job() {
                    format!("{}获得六点经验，疲劳清零，进阶为{}。", g.names[i], m.job())
                } else {
                    format!("{}获得六点经验，疲劳清零。", g.names[i])
                };
                let d = &mut r.disciples[i];
                d.life.office = match m.second {
                    Some(c) => format!("{} · {}", m.job(), JOBS[c]),
                    None => m.job().into(),
                };
                d.life.merit = m.experience;
                d.energy = 5;
                msg
            }
            _ => return Err("当前身份无法执行该操作".into()),
        };
        if let Some(i) = hero {
            r.mark(tick, i, r.disciples[i].x, msg.clone());
            if let Some(w) = self
                .watches
                .iter_mut()
                .find(|w| w.region == index && Some(w.uid) == uid)
            {
                w.entries.push_front(crate::atlas::Notice {
                    tick,
                    region: index,
                    text: msg.clone(),
                });
                w.entries.truncate(36);
            }
        } else {
            r.public_record(tick, r.land.coord(1), msg.clone())
        }
        self.note(tick, index, msg);
        Ok(())
    }
}
#[test]
fn authority_and_targets_are_scoped() {
    let mut w = Save::new_campaign(42, true);
    let r = &mut w.state;
    assert!(r.intervene(0, 1, "会长", Some(0), "育新", None).is_err());
    r.intervene(0, 0, "会长", Some(0), "育新", None).unwrap();
    assert_eq!(r.regions[0].land.policy, "育新");
    assert!(r.intervene(0, 0, "观察", None, "赐金", None).is_err());
    assert!(r.intervene(0, 0, "造物主", None, "赐福", None).is_err());
    r.watch(0, 1, 0).unwrap();
    r.intervene(0, 0, "造物主", None, "赐福", Some(1)).unwrap();
    assert_eq!(r.watches[0].entries.len(), 1);
    assert_eq!(
        r.regions[0].guild.as_ref().unwrap().members[0].experience,
        6
    );
    r.intervene(0, 0, "造物主", None, "星谕", None).unwrap();
    for _ in 0..20 {
        w.advance()
    }
    assert_eq!(w.state.regions[0].guild.as_ref().unwrap().quest, 5);
}
#[test]
fn open_routes_and_sustain_generations() {
    for seed in 0..12 {
        let mut w = Save::new_campaign(seed, true);
        for _ in 0..240 * 320 {
            w.advance();
            if w.tick.is_multiple_of(240) {
                assert!(w.state.valid());
            }
        }
        assert_eq!(w.state.regions.len(), 9);
        assert!(w
            .state
            .regions
            .iter()
            .all(|r| !r.guild.as_ref().unwrap().alumni.is_empty()));
        assert!(!w.state.accords.is_empty());
    }
}
