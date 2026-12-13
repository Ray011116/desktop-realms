use crate::{qinglan::Qinglan, world::Rules};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub fn roll(seed: u32, index: u64) -> u32 {
    let mut z = (seed as u64).wrapping_add(index.wrapping_mul(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    (z ^ (z >> 31)) as u32
}
fn pick(chars: &str, n: u32) -> char {
    chars
        .chars()
        .nth(n as usize % chars.chars().count())
        .unwrap()
}
pub fn person(seed: u32, id: u32) -> String {
    format!(
        "{}{}{}",
        pick(
            "黎林段沈方陆白叶温苏程钟姜顾许洛谢云江楚",
            roll(seed, id as u64 + 200)
        ),
        pick(
            "素听小映怀予澄寻青微南含之凌时如晚飞书明",
            roll(seed, id as u64 + 400)
        ),
        pick(
            "宁岚雨雪舟松影歌川野尘玉棠灯月星泉云羽澜",
            roll(seed, id as u64 + 600)
        )
    )
}
pub fn style(seed: u32, id: u32) -> String {
    format!(
        "{}{}诀",
        pick("归玄太赤问素流丹", roll(seed, id as u64 + 33)),
        pick("一霜云阳月虚渊心", roll(seed, id as u64 + 86))
    )
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Site {
    pub kind: String,
    pub name: String,
    pub x: i32,
    pub tier: u8,
    pub built: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Land {
    #[serde(default)]
    pub population: u32,
    #[serde(default)]
    pub owner: Option<usize>,
    #[serde(default)]
    pub since: u64,
    #[serde(default)]
    pub era: u32,
    #[serde(default)]
    pub heritage: usize,
    #[serde(default)]
    pub former: Vec<String>,
    #[serde(default)]
    pub lean: u32,
    pub seed: u32,
    pub name: String,
    pub kind: String,
    pub sites: Vec<Site>,
    pub renown: i32,
    pub policy: String,
    pub ties: i32,
    pub boon_until: u64,
}
impl Default for Land {
    fn default() -> Self {
        Self::new(0, 0, true)
    }
}
impl Land {
    pub fn dormant(&self) -> bool {
        matches!(self.kind.as_str(), "荒野" | "遗址")
    }
    pub fn initialize(&mut self, index: usize) {
        self.heritage = if (2..=4).contains(&index) { index } else { 0 };
        self.era = 1;
        self.population = match index {
            2 => 300,
            1 => 16,
            _ => 25,
        } + roll(self.seed, 45) % if index == 2 { 650 } else { 108 };
        self.owner = match index {
            0 | 1 => Some(0),
            5 => Some(5),
            _ => None,
        };
    }
    pub fn new(seed: u32, index: usize, legacy: bool) -> Self {
        let kind = ["宗门", "分峰", "王朝", "世家", "妖族", "邻宗"][index];
        let end = ["山", "峰", "朝", "庄", "林", "宗"][index];
        let name = if legacy {
            "青岚山".into()
        } else {
            format!(
                "{}{}{}",
                pick("青苍落白丹流天照鸣听幽浮太雾灵长", roll(seed, 1)),
                pick("华竹月星云霄雪岚风川河泉松溪阳沙", roll(seed, 2)),
                end
            )
        };
        let labels = match index {
            2 => ["驿舍", "良田", "御井", "书院", "医馆", "祭坛"],
            3 => ["别院", "药圃", "水井", "家塾", "丹坊", "祖祠"],
            4 => ["树屋", "芝园", "灵潭", "古木", "药窟", "月台"],
            _ => ["居舍", "灵田", "清泉", "经阁", "药庐", "云台"],
        };
        let mut positions = [102, 146, 226, 294, 398, 506];
        if !legacy {
            // Shuffle six non-overlapping lots. The field stays near water.
            let mut lots = [62, 161, 265, 365, 467, 573];
            for i in (1..6).rev() {
                lots.swap(i, roll(seed, 10 + i as u64) as usize % (i + 1))
            }
            let near = (2..6).min_by_key(|&j| i32::abs(lots[j] - lots[1])).unwrap();
            lots.swap(2, near);
            for i in 0..6 {
                positions[i] = lots[i] + (roll(seed, i as u64 + 20) % 19) as i32 - 9
            }
        }
        let sites = labels
            .into_iter()
            .enumerate()
            .map(|(i, label)| Site {
                kind: ["home", "field", "spring", "books", "lab", "altar"][i].into(),
                name: label.into(),
                x: positions[i],
                tier: if i == 3 && legacy { 2 } else { 1 },
                built: 0,
            })
            .collect();
        let mut land = Self {
            population: 0,
            owner: None,
            since: 0,
            era: 0,
            heritage: 0,
            former: vec![],
            lean: 0,
            seed,
            name,
            kind: kind.into(),
            sites,
            renown: 30 + (roll(seed, 31) % 35) as i32,
            policy: "放养".into(),
            ties: 0,
            boon_until: 0,
        };
        land.initialize(index);
        land
    }
    pub fn coord(&self, index: usize) -> i32 {
        self.sites[index].x
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Notice {
    pub tick: u64,
    pub region: usize,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Journey {
    pub source: usize,
    pub destination: usize,
    pub who: usize,
    pub name: String,
    pub depart: u64,
    pub arrival: u64,
    pub back: u64,
    pub arrived: bool,
    pub gift: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Realm {
    #[serde(default)]
    pub book: crate::qinglan::annals::Almanac,
    #[serde(default)]
    pub watches: Vec<crate::qinglan::chronicle::Watch>,
    #[serde(default)]
    pub accords: Vec<crate::qinglan::accord::Accord>,
    #[serde(default)]
    pub history: VecDeque<Notice>,
    pub seed: u32,
    pub regions: Vec<Qinglan>,
    pub notices: VecDeque<Notice>,
    pub trips: Vec<Journey>,
}
impl Default for Realm {
    fn default() -> Self {
        Self::generate(7102, None)
    }
}
impl Realm {
    pub fn valid(&self) -> bool {
        (6..=12).contains(&self.regions.len())
            && self.book.issues.len() <= 12
            && self.book.retired.len() <= 96
            && self.watches.len() <= 12
            && self.watches.iter().all(|w| w.region < self.regions.len())
            && self.regions.iter().all(|r| {
                r.banner.leader.is_none_or(|i| {
                    self.regions
                        .get(i)
                        .is_some_and(|s| s.banner.leader.is_none() && !s.land.dormant())
                }) && r.land.owner.is_none_or(|i| {
                    self.regions
                        .get(i)
                        .is_some_and(|s| s.land.owner == Some(i) && !s.land.dormant())
                })
            })
            && self
                .regions
                .iter()
                .all(|r| r.guild.is_some() == self.fantasy() && r.valid())
            && self.trips.iter().all(|j| {
                j.source < self.regions.len()
                    && j.destination < self.regions.len()
                    && j.who < self.regions[j.source].count()
            })
    }
    pub fn generate(seed: u32, legacy: Option<Qinglan>) -> Self {
        let mut regions = Vec::new();
        for i in 0..6 {
            let sub = roll(seed, i as u64 + 44);
            regions.push(Qinglan::generate(Land::new(sub, i, false)));
        }
        if let Some(mut home) = legacy {
            home.adopt(seed);
            regions[0] = home;
        }
        Self {
            seed,
            history: VecDeque::new(),
            book: Default::default(),
            watches: vec![],
            accords: Vec::new(),
            regions,
            notices: VecDeque::new(),
            trips: Vec::new(),
        }
    }
    pub fn note(&mut self, tick: u64, region: usize, text: String) {
        self.notices.push_front(Notice { tick, region, text });
        self.notices.truncate(64);
    }
    fn journeys(&mut self, tick: u64) {
        if tick % 240 == 60 {
            let n = self.regions.len();
            let from = ((tick / 240) % n as u64) as usize;
            let to = (from + 1 + roll(self.seed, tick) as usize % (n - 1)) % n;
            if self.regions[to].land.dormant() {
                return;
            }
            let target = self.regions[to].land.name.clone();
            if let Some((who, name)) = self.regions[from].depart(tick, &target) {
                self.trips.push(Journey {
                    source: from,
                    destination: to,
                    who,
                    name: name.clone(),
                    depart: tick,
                    arrival: tick + 35,
                    back: tick + 90,
                    arrived: false,
                    gift: 0,
                });
                self.note(
                    tick,
                    from,
                    format!(
                        "{} 离开{}，携丹前往{}。",
                        name, self.regions[from].land.name, self.regions[to].land.name
                    ),
                );
            }
        }
        let mut reports = vec![];
        for j in &mut self.trips {
            if !j.arrived && tick >= j.arrival {
                j.arrived = true;
                let src = &self.regions[j.source].land.name.clone();
                let dst = &mut self.regions[j.destination];
                j.gift = dst.gift();
                let what = dst.receive(tick, &j.name, src);
                reports.push((
                    j.destination,
                    format!("{}到达{}，{}", j.name, dst.land.name, what),
                ));
            }
            if tick >= j.back {
                let dest = self.regions[j.destination].land.name.clone();
                self.regions[j.source].return_home(tick, j.who, &dest, j.gift);
                reports.push((
                    j.source,
                    format!("{}从{}带回{}株药材。", j.name, dest, j.gift),
                ));
            }
        }
        self.trips.retain(|j| j.back > tick);
        for (i, t) in reports {
            self.note(tick, i, t)
        }
    }
}
impl Rules for Realm {
    const ID: &'static str = "fangcun";
    fn identity(&self) -> &'static str {
        if self.fantasy() {
            "starbridge"
        } else {
            Self::ID
        }
    }
    const VERSION: u32 = 3;
    fn advance(&mut self, tick: u64) {
        let before = tick.is_multiple_of(240).then(|| self.before_year());
        if self.fantasy() {
            self.advance_guilds(tick);
            self.markets(tick);
            self.councils(tick);
            if let Some(previous) = before {
                self.annual(tick, previous)
            }
            return;
        }
        for region in &mut self.regions {
            region.advance(tick)
        }
        if tick.is_multiple_of(240) {
            self.year(tick);
            self.diplomacy(tick);
        }
        if !self.trips.is_empty() || tick % 240 == 60 {
            self.journeys(tick);
        }
        if tick.is_multiple_of(360) {
            let i = roll(self.seed, tick + 23) as usize % self.regions.len();
            if !self.regions[i].land.dormant() {
                let r = &mut self.regions[i];
                let report = r.encounter(tick);
                self.note(tick, i, report);
                if let Some(aid) = Qinglan::aid(&mut self.regions, i, tick, &self.accords) {
                    self.note(tick, i, aid)
                }
            }
        }
        if !self.watches.is_empty() {
            self.collect_stories(tick)
        }
        self.markets(tick);
        self.councils(tick);
        if let Some(previous) = before {
            self.annual(tick, previous)
        }
    }
}
