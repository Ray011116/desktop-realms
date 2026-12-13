use super::*;
#[derive(Debug, Default, PartialEq, Clone, Serialize, Deserialize)]
pub struct Life {
    #[serde(default)]
    pub house: society::Household,
    #[serde(default)]
    pub wish: wish::Wish,
    pub uid: u32,
    pub age: u32,
    pub talent: u8,
    pub appearance: u32,
    pub master: String,
    #[serde(default)]
    pub mentor: u32,
    #[serde(default)]
    pub office: String,
    pub method: String,
    pub stage: u8,
    #[serde(default)]
    pub years: u32,
    #[serde(default)]
    pub effort: u32,
    #[serde(default)]
    pub pouch: u64,
    #[serde(default)]
    pub path: Vec<String>,
    pub merit: u32,
    pub attempts: u32,
    pub away: bool,
    pub relic: String,
    pub nature: String,
    #[serde(default)]
    pub duty: usize,
    #[serde(default)]
    pub omen_until: u64,
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Ancestor {
    uid: u32,
    name: String,
    age: u32,
    master: String,
    #[serde(default)]
    cause: String,
    heir: String,
    method: String,
    relic: String,
    tick: u64,
}
impl Life {
    pub(super) fn new(seed: u32, id: u32, young: bool) -> Self {
        let a = roll(seed, id as u64 + 75);
        Self {
            uid: id,
            age: if young { 15 } else { 18 + a % 29 },
            talent: 2 + (a % 5) as u8,
            appearance: roll(seed, id as u64 + 109),
            nature: ["重诺", "勤修", "好游", "念旧"][(a / 7 % 4) as usize].into(),
            ..Default::default()
        }
    }
}
impl Qinglan {
    pub(super) fn departure(&self, uid: u32) -> Option<String> {
        self.retired
            .iter()
            .find(|a| a.uid == uid)
            .map(|a| format!("{}，传承交给{}。", a.cause, a.heir))
    }
    // Version 2 stored master names only. Do not guess between namesakes or
    // attach a historical teacher to a later occupant of the same slot.
    pub fn migrate_society(&mut self, tick: u64) {
        for i in 0..self.disciples.len() {
            let d = &self.disciples[i];
            if d.life.mentor != 0
                || d.life.master.is_empty()
                || self.retired.iter().any(|r| r.name == d.life.master)
            {
                continue;
            }
            let mut candidates = self
                .disciples
                .iter()
                .filter(|m| m.life.uid < d.life.uid && m.name == d.life.master);
            if let (Some(m), None) = (candidates.next(), candidates.next()) {
                self.disciples[i].life.mentor = m.life.uid;
            }
        }
        self.offices(tick);
    }
    pub fn valid(&self) -> bool {
        if self.tales.len() > 12
            || self
                .tales
                .iter()
                .any(|t| t.turns.is_empty() || t.turns.len() > 6 || t.route.is_some_and(|v| v >= 5))
            || self.market.specialty >= 2
            || self.market.stock.iter().any(|&n| n > 18)
            || self.market.log.len() > 6
            || self
                .disciples
                .iter()
                .any(|d| d.life.wish.route >= if self.guild.is_some() { 5 } else { 4 })
        {
            return false;
        }
        if let Some(g) = &self.guild {
            return self.guild_valid(g);
        }
        (if self.land.dormant() {
            self.disciples.is_empty()
        } else {
            (5..=7).contains(&self.disciples.len())
        }) && self.land.population >= self.disciples.len() as u32
            && (6..=8).contains(&self.land.sites.len())
            && self
                .land
                .sites
                .iter()
                .all(|s| (1..=3).contains(&s.tier) && (0..=640).contains(&s.x))
            && self.disciples.iter().all(|d| {
                d.life.stage <= 7
                    && d.level <= 13
                    && (0..=640).contains(&d.x)
                    && (0..=640).contains(&d.target)
            })
    }
    pub fn count(&self) -> usize {
        self.disciples.len()
    }
    pub fn generate(land: Land) -> Self {
        let mut r = Self {
            land,
            ..Default::default()
        };
        let seed = r.land.seed;
        let mut duties = [0usize, 1, 2, 3, 4];
        for i in (1..5).rev() {
            duties.swap(i, roll(seed, i as u64 + 172) as usize % (i + 1));
        }
        let base = r.disciples.clone();
        for (i, d) in r.disciples.iter_mut().enumerate() {
            let uid = i as u32 + 1;
            *d = base[duties[i]].clone();
            d.life = Life::new(seed, uid, false);
            d.life.duty = duties[i];
            d.name = person(seed, uid);
            d.x = r.land.coord(0) + i as i32 * 5;
            d.origin = Some(d.x);
            d.target = d.task.at(&r.land);
        }
        r.offices(0);
        r.aspirations();
        r
    }
    pub fn adopt(&mut self, seed: u32) {
        self.land.seed = seed;
        self.land.initialize(0);
        self.migrate_ranks();
        self.next_id = 6;
        for (i, d) in self.disciples.iter_mut().enumerate() {
            d.life = Life::new(seed, 1 + i as u32, false);
            d.life.duty = i;
            d.life.appearance = i as u32;
        }
        self.offices(0);
        self.aspirations();
        for e in self.events.iter_mut().chain(self.milestones.iter_mut()) {
            if let Some(d) = self.disciples.get(e.who) {
                e.uid = d.life.uid;
                e.actor = d.name.clone()
            }
        }
    }
    pub(super) fn mark(&mut self, tick: u64, i: usize, site: i32, text: String) {
        let d = &self.disciples[i];
        self.milestones.push_front(Event {
            cue: None,
            tick,
            who: i,
            site,
            text,
            milestone: true,
            actor: d.name.clone(),
            uid: d.life.uid,
        });
        self.milestones.truncate(90);
    }
    pub(super) fn public_record(&mut self, tick: u64, x: i32, text: String) {
        self.milestones.push_front(Event {
            cue: None,
            tick,
            who: usize::from(u16::MAX),
            actor: self.land.name.clone(),
            uid: 0,
            site: x,
            text,
            milestone: true,
        });
        self.milestones.truncate(90);
    }
    fn student(&mut self, mentor: usize) -> Disciple {
        let id = self.next_id;
        self.next_id += 1;
        let m = &self.disciples[mentor];
        let mut d = Disciple::new(&person(self.land.seed, id), self.land.coord(0), Task::研读);
        d.life = Life::new(self.land.seed, id, true);
        d.life.wish.init(self.land.seed, id, false, &d.life.nature);
        d.life.duty = 4;
        d.life.master = m.name.clone();
        d.life.mentor = m.life.uid;
        d.life.office = if self.chief == m.life.uid {
            "亲传"
        } else {
            "外门"
        }
        .into();
        d.life.method = m.life.method.clone();
        d.target = self.land.coord(3);
        d.reason = format!("刚拜{}为师，到经阁领一卷心法。", m.name);
        d
    }
    fn enroll(&mut self, tick: u64, d: Disciple) {
        let record = format!(
            "从普通门人中脱颖而出，拜{}为师，入门研习心法。",
            d.life.master
        );
        let index = self.disciples.len();
        self.disciples.push(d);
        self.mark(tick, index, self.land.coord(0), record);
    }
    pub(super) fn succession(&mut self, index: usize, tick: u64, calamity: bool) {
        let source = self.disciples[index].clone();
        self.end_tale(source.life.uid, tick);
        let house = self.successor_house(index);
        self.forget(source.life.uid);
        let mentor = self
            .disciples
            .iter()
            .enumerate()
            .filter(|(i, d)| *i != index && !d.life.away)
            .max_by_key(|(_, d)| (d.life.stage, d.level, d.life.age))
            .map(|(i, _)| i)
            .unwrap_or((index + 1) % 5);
        let mut junior = self.student(mentor);
        junior.life.house = house;
        if junior.life.house.guardian != 0 {
            junior.life.talent = (junior.life.talent + 1).min(9)
        }
        junior.life.duty = source.life.duty;
        let heir = self
            .disciples
            .iter()
            .enumerate()
            .find(|(i, d)| *i != index && d.life.mentor == source.life.uid)
            .map(|(i, _)| i);
        let relic = if source.life.relic.is_empty() {
            format!("{}的手札", source.name)
        } else {
            source.life.relic.clone()
        };
        let successor = match heir {
            Some(j) => &mut self.disciples[j],
            None => &mut junior,
        };
        successor.life.relic = relic.clone();
        if !source.life.method.is_empty() {
            successor.life.method = source.life.method.clone();
        }
        let heir_name = successor.name.clone();
        let cause = if calamity {
            "大天劫陨落"
        } else {
            "寿尽"
        };
        self.pills += source.life.pouch;
        self.retired.push_front(Ancestor {
            uid: source.life.uid,
            cause: cause.into(),
            name: source.name.clone(),
            age: source.life.age,
            master: source.life.master.clone(),
            heir: heir_name.clone(),
            method: source.life.method,
            relic: relic.clone(),
            tick,
        });
        self.retired.truncate(80);
        self.mark(
            tick,
            index,
            source.x,
            format!(
                "{cause}，享年{}岁。{}传给{}。",
                source.life.age, relic, heir_name
            ),
        );
        self.disciples[index] = junior;
        if calamity {
            self.highlight(air::Cue::天劫)
        }
        self.mark(
            tick,
            index,
            self.land.coord(0),
            format!(
                "拜{}为师，接过{}的职事。",
                self.disciples[index].life.master, source.name
            ),
        );
    }
    pub(super) fn evolve(&mut self, tick: u64) {
        if self.next_id == 0 || self.disciples[0].life.uid == 0 {
            return;
        }
        if self.land.boon_until >= tick && tick.is_multiple_of(10) {
            self.spring = 3;
        }
        if tick.is_multiple_of(240) {
            for i in 0..self.disciples.len() {
                self.birthday(i, tick);
            }
            self.gathering(tick);
            self.specialty(tick);
            if self.disciples.len() < 7
                && self.land.population >= 40
                && self.pills >= 3
                && tick.is_multiple_of(1440)
            {
                let m = self
                    .disciples
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| !d.life.away)
                    .max_by_key(|(_, d)| (d.life.stage, d.level, d.life.age))
                    .map_or(0, |(i, _)| i);
                let d = self.student(m);
                self.pills -= 2;
                self.mark(
                    tick,
                    m,
                    self.land.coord(3),
                    format!("收{}入门，赠两枚丹药。", d.name),
                );
                self.enroll(tick, d)
            }
            self.land.renown = (self.land.renown
                + if self.herbs > 0 || self.pills >= 2 {
                    2
                } else {
                    -2
                })
            .clamp(0, 100);
            if self.pills >= 6 && self.land.renown >= 38 && tick.is_multiple_of(720) {
                if self.land.sites.len() < 8 && self.expand(tick, false) {
                    return;
                }
                let start = roll(self.land.seed, tick) % 6;
                if let Some(i) = (0..6)
                    .map(|n| ((n + start) % 6) as usize)
                    .find(|&i| self.land.sites[i].tier < 3)
                {
                    self.improve(i, tick, "门人集资");
                }
            } else if self.land.renown <= 25 {
                let i = roll(self.land.seed, tick) % 6;
                let s = &mut self.land.sites[i as usize];
                if s.tier > 1 {
                    s.tier -= 1;
                    let x = s.x;
                    let msg = format!("{}年久失修，退至{}阶。", s.name, s.tier);
                    self.public_record(tick, x, msg);
                }
            }
        }
    }
    fn expand(&mut self, tick: u64, divine: bool) -> bool {
        let seed = self.land.seed;
        let kind = if self.spring == 0 || self.water < 2 {
            "pond"
        } else if self.land.ties >= 6 {
            "inn"
        } else if self.land.kind == "妖族" {
            "grove"
        } else {
            "stele"
        };
        let pool = [kind, "pond", "inn", "grove", "stele"];
        let Some(k) = pool
            .into_iter()
            .find(|k| !self.land.sites.iter().any(|s| s.kind == *k))
        else {
            return false;
        };
        let Some(x) = (22..620)
            .filter(|&x| {
                self.land.sites.iter().all(|s| {
                    (s.x - x).abs()
                        >= if s.kind == "books" || s.kind == "altar" {
                            52
                        } else {
                            42
                        }
                })
            })
            .max_by_key(|&x| roll(seed, tick + x as u64))
        else {
            return false;
        };
        let name = match k {
            "pond" => "蓄灵池",
            "inn" => "归客亭",
            "grove" => "灵兽园",
            _ => "问道碑",
        };
        self.land.sites.push(crate::atlas::Site {
            kind: k.into(),
            name: name.into(),
            x,
            tier: 1,
            built: tick,
        });
        if divine {
            self.public_record(tick, x, format!("天道凝灵，在此造出{name}。"))
        } else {
            self.pills -= 3;
            self.public_record(tick, x, format!("择地新建{name}，耗去三枚护脉丹。"));
        }
        true
    }
    fn improve(&mut self, i: usize, tick: u64, by: &str) {
        self.pills -= 3;
        let s = &mut self.land.sites[i];
        s.tier += 1;
        s.built = tick;
        let msg = format!("{}，以三枚丹药扩建{}至{}阶。", by, s.name, s.tier);
        let x = s.x;
        self.public_record(tick, x, msg)
    }
    pub fn depart(&mut self, tick: u64, destination: &str) -> Option<(usize, String)> {
        if self.pills == 0 || self.land.dormant() {
            return None;
        }
        let i = self
            .disciples
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.carrying && !d.life.away && d.task != Task::闭关)
            .max_by_key(|(_, d)| (d.life.nature == "好游", d.energy))
            .map(|(i, _)| i)?;
        self.pills -= 1;
        let d = &mut self.disciples[i];
        d.life.away = true;
        let name = d.name.clone();
        self.mark(
            tick,
            i,
            self.land.coord(0),
            format!("携一枚丹药外出历练，前往{destination}。"),
        );
        Some((i, name))
    }
    pub fn receive(&mut self, tick: u64, name: &str, source: &str) -> String {
        self.pills += 1;
        let gift = 2.min(self.herbs);
        self.herbs -= gift;
        self.land.ties = (self.land.ties
            + if self.land.sites.iter().any(|s| s.kind == "inn") {
                6
            } else {
                3
            })
        .min(100);
        self.public_record(
            tick,
            self.land.coord(0),
            format!("接待{source}来客{name}，收到一枚丹药，回赠{gift}株药材。"),
        );
        format!("赠丹结交，换得{gift}株药材。")
    }
    pub fn return_home(&mut self, tick: u64, i: usize, dest: &str, gift: u8) {
        let d = &mut self.disciples[i];
        d.life.away = false;
        d.x = self.land.coord(0);
        d.origin = Some(d.x);
        self.herbs = self.herbs.saturating_add(gift).min(9);
        self.land.ties = (self.land.ties + 2).min(100);
        self.mark(
            tick,
            i,
            self.land.coord(0),
            format!("从{dest}归来，携回{gift}株药材。"),
        )
    }
    pub fn encounter(&mut self, tick: u64) -> String {
        let favorable = roll(self.land.seed, tick) % 100
            < 45 + self.land.ties as u32 / 2
                + if self.land.sites.iter().any(|s| s.kind == "grove") {
                    8
                } else {
                    0
                };
        let (success, setback) = match self.land.kind.as_str() {
            "王朝" => ("朝廷开仓赈济各乡", "大旱，郡县请求赈灾"),
            "妖族" => ("山林灵兽群迁入", "灵兽迁徙，旧巢空置"),
            "世家" => ("族人开辟新商道", "商道中断"),
            _ => ("举行论道大会", "山洪冲断栈道"),
        };
        let event = if favorable {
            self.spring = 3;
            self.land.renown = (self.land.renown + 6).min(100);
            success
        } else {
            self.spring = 0;
            self.land.ties = (self.land.ties - 6).max(0);
            self.land.renown = (self.land.renown - 9).max(0);
            setback
        };
        self.public_record(tick, self.land.coord(0), event.into());
        format!(
            "{} · {}，声望现为{}。",
            self.land.name, event, self.land.renown
        )
    }
    pub fn aid(
        regions: &mut [Self],
        index: usize,
        tick: u64,
        edges: &[accord::Accord],
    ) -> Option<String> {
        if regions[index].spring > 0 {
            return None;
        }
        let (from, donor) = regions
            .iter_mut()
            .enumerate()
            .filter(|(i, r)| *i != index && !r.land.dormant() && r.pills >= 3)
            .filter(|(i, _)| accord::affinity(edges, index, *i) > -4)
            .max_by_key(|(i, r)| {
                (
                    accord::affinity(edges, index, *i) >= 5,
                    r.land.ties + r.land.renown,
                )
            })?;
        donor.pills -= 2;
        donor.land.ties = (donor.land.ties + 4).min(100);
        let source = donor.land.name.clone();
        let target = &mut regions[index];
        target.pills += 2;
        target.land.ties = (target.land.ties + 2).min(100);
        let msg = format!("{}遇困，{}送来两枚护脉丹。", target.land.name, source);
        target.public_record(tick, target.land.coord(0), msg.clone());
        regions[from].public_record(tick, regions[from].land.coord(0), msg.clone());
        Some(msg)
    }
    pub fn govern(&mut self, tick: u64, cmd: &str) -> Result<String, String> {
        if self.land.dormant() {
            return Err("此处尚未形成聚落".into());
        }
        let msg = match cmd {
            "招徒" => {
                if self.disciples.len() >= 7 {
                    return Err("居舍已满，暂可容纳七人".into());
                }
                if self.pills < 2 {
                    return Err("招徒需备两枚护脉丹".into());
                }
                let mentor = self
                    .disciples
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| !d.life.away)
                    .max_by_key(|(_, d)| (d.life.stage, d.level, d.life.age))
                    .map_or(0, |(i, _)| i);
                let d = self.student(mentor);
                self.pills -= 2;
                let msg = format!("掌门招纳{}，拜{}为师。", d.name, d.life.master);
                self.mark(tick, mentor, self.land.coord(0), msg.clone());
                self.enroll(tick, d);
                msg
            }
            "造境" => {
                if self.land.sites.len() >= 8 {
                    return Err("本地已无空余地块".into());
                }
                if !self.expand(tick, true) {
                    return Err("没有合适地块".into());
                }
                format!("天道凝灵，造出{}。", self.land.sites.last().unwrap().name)
            }
            "放养" | "传功" | "护田" => {
                self.land.policy = cmd.into();
                format!("掌门改定方针为{cmd}。")
            }
            "扩建" => {
                if self.pills < 3 {
                    return Err("扩建需要三枚护脉丹".into());
                }
                let index = (0..6).min_by_key(|&i| self.land.sites[i].tier).unwrap();
                if self.land.sites[index].tier == 3 {
                    return Err("各处已建至三阶".into());
                }
                self.improve(index, tick, "掌门下令");
                format!("掌门扩建{}。", self.land.sites[index].name)
            }
            "降雨" => {
                self.spring = 3;
                self.water = 6;
                self.land.boon_until = tick + 90;
                "天道降雨，灌满药田，未来九十步持续回泉。".into()
            }
            "点化" => {
                let (i, d) = self
                    .disciples
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, d)| !d.life.away && d.life.talent < 9)
                    .min_by_key(|(_, d)| d.life.talent)
                    .ok_or("当前无人可点化")?;
                d.life.talent += 1;
                let msg = format!("天道点化{}，悟性升至{}。", d.name, d.life.talent);
                let x = d.x;
                self.mark(tick, i, x, msg.clone());
                msg
            }
            "造物" => {
                self.pills += 3;
                format!("天道赐下三枚护脉丹，收入{}公库。", self.land.name)
            }
            _ => return Err("未知干预".into()),
        };
        Ok(msg)
    }
}
