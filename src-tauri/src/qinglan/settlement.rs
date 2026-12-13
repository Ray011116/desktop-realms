use super::*;
use crate::atlas::{Notice, Realm};
const YEAR: u64 = 240;

impl Qinglan {
    pub fn migrate_ranks(&mut self) {
        for d in &mut self.disciples {
            if d.founded {
                d.level = 13;
                d.life.merit =
                    d.life.merit.min(100) * cultivation::NEED[d.life.stage.min(7) as usize] / 100;
            } else if d.level == 9 {
                d.level = 13
            }
        }
    }
    pub fn bestow(&mut self, tick: u64, uid: u32, cmd: &str) -> Result<String, String> {
        let i = self
            .disciples
            .iter()
            .position(|d| d.life.uid == uid)
            .ok_or("此人已不在这里，请重新选择")?;
        let d = &mut self.disciples[i];
        let msg = match cmd {
            "造物" => {
                d.life.pouch += 3;
                format!("天道赐下三枚护脉丹，存入{}的行囊。", d.name)
            }
            "点化" if d.life.talent < 9 => {
                d.life.talent += 1;
                format!("天道点化{}，悟性升至{}。", d.name, d.life.talent)
            }
            _ => return Err("悟性已达上限或指令不适用".into()),
        };
        let x = d.x;
        self.mark(tick, i, x, msg.clone());
        Ok(msg)
    }
    pub fn new_wild(seed: u32, tick: u64) -> Self {
        let mut r = Self::generate(Land::new(seed, 0, false));
        r.disciples.clear();
        r.chief = 0;
        r.land.kind = "荒野".into();
        r.land.owner = None;
        r.land.population = 0;
        r.land.renown = 0;
        r.land.since = tick;
        r.herbs = 0;
        r
    }
    fn resettle(&mut self, tick: u64, kind: usize, owner: Option<usize>, arrive: u32) {
        let old = &self.land;
        let mut land = Land::new(roll(old.seed, tick), kind, false);
        land.former = old.former.clone();
        land.former.push(old.name.clone());
        if land.former.len() > 8 {
            land.former.remove(0);
        }
        land.era = old.era + 1;
        land.owner = owner;
        land.since = tick;
        land.population = arrive;
        let mut next = Self::generate(land);
        next.next_id = self.next_id;
        for d in &mut next.disciples {
            let duty = d.life.duty;
            d.life = evolution::Life::new(next.land.seed, next.next_id, false);
            d.life.duty = duty;
            d.name = person(next.land.seed, next.next_id);
            next.next_id += 1;
        }
        next.retired = std::mem::take(&mut self.retired);
        next.chief = 0;
        next.offices(tick);
        next.aspirations();
        *self = next;
    }
    fn census(&mut self, tick: u64) -> Option<String> {
        let l = &mut self.land;
        let roll_year = roll(l.seed, tick + 190);
        let base = match l.kind.as_str() {
            "王朝" => 900,
            "分峰" => 48,
            "世家" => 130,
            "散修" => 22,
            _ => 80,
        };
        let limit =
            base + roll(l.seed, 173) % base * 2 + u32::from(l.sites[0].tier + l.sites[1].tier) * 8;
        let poor = self.pills < 2 && self.herbs == 0;
        let crisis = tick >= l.since + 40 * YEAR && roll_year % 1000 < if poor { 32 } else { 12 };
        let old = l.population;
        let delta = if crisis {
            l.renown = (l.renown - 45).max(0);
            self.pills /= 3;
            -((old * (65 + roll_year / 1000 % 34) / 100) as i32)
        } else if poor || l.renown < 25 || (l.lean > 0 && self.pills < 6) {
            -(1 + (old / 18) as i32)
        } else if old < limit {
            (1 + roll_year % 4 + old / 22) as i32
        } else {
            -(roll_year as i32 & 3)
        };
        l.population = old
            .saturating_add_signed(delta)
            .max(self.disciples.len() as u32);
        if l.population < 13 {
            l.lean += 1
        } else {
            l.lean = 0
        }
        if l.population > 60 && self.pills >= 4 {
            self.pills -= 1;
            // The outer school consumes supplies, but has no per-person task queue.
            if l.population > 150 && self.pills > 8 {
                self.pills -= 1
            }
        }
        if l.lean >= 3 && !self.disciples.iter().any(|d| d.life.stage >= 4) {
            let msg = format!(
                "{}连年凋敝，余下{}人离散，{}等人远走，旧址荒废。",
                l.name, l.population, self.disciples[0].name
            );
            l.former.push(l.name.clone());
            if l.former.len() > 8 {
                l.former.remove(0);
            }
            l.name.push_str("遗址");
            l.kind = "遗址".into();
            l.owner = None;
            l.since = tick;
            l.era += 1;
            l.population = 0;
            for tale in &mut self.tales {
                if !tale.finished {
                    tale.step(tick, "山门离散，余事无从得知。", true)
                }
            }
            l.renown = 0;
            self.disciples.clear();
            self.chief = 0;
            self.bonds.clear();
            return Some(msg);
        }
        if crisis {
            return Some(format!(
                "{}灵脉受损，人口从{}跌至{}，丹库损失大半。",
                l.name, old, l.population
            ));
        }
        None
    }
}

impl Realm {
    pub(super) fn record(&mut self, tick: u64, i: usize, text: String) {
        let r = &mut self.regions[i];
        r.public_record(tick, r.land.coord(0), text.clone());
        self.history.push_front(Notice {
            tick,
            region: i,
            text: text.clone(),
        });
        self.history.truncate(100);
        self.note(tick, i, text);
    }
    fn found(&mut self, tick: u64, i: usize) {
        let seed = self.regions[i].land.seed;
        let parent = self
            .regions
            .iter()
            .enumerate()
            .filter(|(j, r)| {
                *j != i
                    && r.land.owner == Some(*j)
                    && r.land.population >= 65
                    && r.land.renown >= 50
                    && r.pills >= 5
            })
            .max_by_key(|(_, r)| roll(r.land.seed, tick + u64::from(seed)))
            .map(|(j, _)| j);
        let before = self.regions[i].land.name.clone();
        let mut note = String::new();
        let heritage = self.regions[i].land.heritage;
        let (kind, owner, count) = if (2..=4).contains(&heritage) {
            note = [
                "",
                "",
                "旧朝倾覆，新主招徕流民，",
                "族人重聚，",
                "山林复苏，妖族归来，",
            ][heritage]
                .into();
            (heritage, None, 35 + roll(seed, tick + 2) % 85)
        } else if let Some(j) = parent.filter(|_| !roll(seed, tick + 41).is_multiple_of(3)) {
            let r = &mut self.regions[j];
            let count = r.land.population / 4;
            r.land.population -= count;
            r.pills -= 4;
            note = format!("{}拨出四枚丹药，派出{}人，", r.land.name, count);
            (1, Some(j), count)
        } else {
            (0, Some(i), 16 + roll(seed, tick + 9) % 35)
        };
        let r = &mut self.regions[i];
        r.resettle(tick, kind, owner, count + r.land.population);
        if kind == 1 {
            r.pills = 4
        }
        let msg = format!("{note}在{before}立{}{}。", r.land.kind, r.land.name);
        self.record(tick, i, msg);
        self.regions[i].highlight(air::Cue::立派)
    }

    fn independent(&mut self, tick: u64, i: usize) {
        let l = &mut self.regions[i].land;
        let old = l.name.clone();
        l.former.push(old.clone());
        if l.former.len() > 8 {
            l.former.remove(0);
        }
        l.name = format!("{}宗", old.trim_end_matches('峰'));
        l.kind = "宗门".into();
        l.owner = Some(i);
        l.since = tick;
        l.era += 1;
        l.policy = "放养".into();
        let msg = format!("{}自立门户，改称{}。", old, l.name);
        self.regions[i].offices(tick);
        self.record(tick, i, msg);
        self.regions[i].highlight(air::Cue::自立);
    }

    pub fn year(&mut self, tick: u64) {
        let year = tick / YEAR;
        let n = self.regions.len();
        if n < 8 + (roll(self.seed, 82) % 5) as usize && year.is_multiple_of(8) {
            let r = Qinglan::new_wild(roll(self.seed, 900 + year), tick);
            let msg = format!("云雾散开，发现荒野{}，隐有灵脉。", r.land.name);
            self.regions.push(r);
            self.record(tick, n, msg)
        }
        for i in 0..n {
            let l = &self.regions[i].land;
            let age = (tick - l.since) / YEAR;
            let fate = roll(l.seed, tick);
            if l.dormant() {
                let ruins = l.kind == "遗址";
                if ruins && age == 5 {
                    if let Some(j) = self.regions.iter().position(|r| !r.land.dormant()) {
                        let name = l.name.clone();
                        let team = &mut self.regions[j];
                        team.herbs = (team.herbs + 2).min(9);
                        let msg = format!("{}来客探索{}，带走两株遗药。", team.land.name, name);
                        self.record(tick, i, msg)
                    }
                } else if age >= if ruins { 14 } else { 4 } && fate.is_multiple_of(3) {
                    self.found(tick, i)
                } else if !ruins && age >= 2 {
                    let l = &mut self.regions[i].land;
                    l.population += 2 + fate % 6;
                    if age == 2 {
                        self.record(tick, i, "灵脉初显，散修陆续来此结庐。".into());
                    }
                }
                continue;
            }
            if let Some(msg) = self.regions[i].census(tick) {
                self.record(tick, i, msg);
                let cue = if self.regions[i].land.dormant() {
                    air::Cue::离散
                } else {
                    air::Cue::灵灾
                };
                self.regions[i].highlight(cue)
            }
        }
        for i in 0..n {
            let l = &self.regions[i].land;
            if let Some(j) = l.owner.filter(|&j| j != i) {
                if self.regions[j].land.owner != Some(j)
                    || (l.population >= 72
                        && l.renown >= 65
                        && tick - l.since >= 40 * YEAR
                        && roll(l.seed, tick + 13).is_multiple_of(20))
                {
                    self.independent(tick, i)
                }
            }
        }
    }
}
