use crate::atlas::{person, roll, style, Land};
use crate::world::Rules;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
pub mod accord;
mod adventure;
pub mod air;
pub mod annals;
#[cfg(test)]
mod balance;
pub mod chronicle;
mod commerce;
pub mod cultivation;
mod evolution;
pub mod league;
mod settlement;
mod society;
mod tales;
mod wish;

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
enum Task {
    集结,
    出发,
    归队,
    休整,
    练习,
    采购,
    采药,
    送药,
    炼丹,
    研读,
    打坐,
    取水,
    浇田,
    小憩,
    闭关,
}

impl Task {
    fn at(self, land: &Land) -> i32 {
        if land.seed == 0 && land.name == "青岚山" {
            return self.destination();
        }
        let i = match self {
            Self::集结 | Self::归队 => 1,
            Self::出发 => 5,
            Self::休整 => 0,
            Self::练习 => 3,
            Self::采购 => 2,
            Self::小憩 => 0,
            Self::采药 | Self::浇田 => 1,
            Self::取水 => 2,
            Self::研读 => 3,
            Self::送药 | Self::炼丹 => 4,
            Self::闭关 | Self::打坐 => 5,
        };
        land.coord(i)
            + match self {
                Self::送药 => -12,
                Self::浇田 => 13,
                Self::炼丹 => 7,
                _ => 0,
            }
    }
    fn destination(self) -> i32 {
        match self {
            Self::集结 | Self::出发 | Self::归队 | Self::休整 | Self::练习 | Self::采购 => {
                320
            }
            Self::采药 => 141,
            Self::送药 => 378,
            Self::炼丹 => 410,
            Self::研读 => 288,
            Self::打坐 | Self::闭关 => 504,
            Self::取水 => 227,
            Self::浇田 => 163,
            Self::小憩 => 96,
        }
    }
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Disciple {
    #[serde(default)]
    life: evolution::Life,
    name: String,
    x: i32,
    #[serde(default)]
    origin: Option<i32>,
    target: i32,
    task: Task,
    left: u8,
    energy: u8,
    carrying: bool,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    progress: u32,
    #[serde(default = "first_level")]
    level: u8,
    #[serde(default)]
    founded: bool,
    #[serde(default)]
    yielded: bool,
    #[serde(default)]
    pledged: bool,
}
fn first_level() -> u8 {
    1
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
struct Event {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cue: Option<air::Cue>,
    #[serde(default)]
    actor: String,
    #[serde(default)]
    uid: u32,
    tick: u64,
    who: usize,
    site: i32,
    text: String,
    milestone: bool,
}
impl Disciple {
    fn new(name: &str, x: i32, task: Task) -> Self {
        Self {
            life: Default::default(),
            name: name.into(),
            x,
            origin: Some(x),
            target: task.destination(),
            task,
            left: 6,
            energy: 4,
            carrying: false,
            reason: match task {
                Task::采药 => "青芝成熟，先为药庐备下药材。",
                Task::取水 => "灵田只有半畦水，趁泉水充沛去挑一担。",
                Task::研读 => "今日先到经阁研读吐纳法。",
                Task::炼丹 => "药庐还存着一株青芝，刚好够开炉。",
                _ => "趁云台清静，先练一轮吐纳。",
            }
            .into(),
            progress: 0,
            level: 1,
            founded: false,
            yielded: false,
            pledged: false,
        }
    }
    fn set(&mut self, task: Task, index: usize, reason: &str, land: &Land) {
        self.reason = reason.into();
        self.task = task;
        self.origin = Some(self.x);
        self.target = task.at(land) + index as i32 * 4 - 8;
        self.left = if task == Task::闭关 {
            24
        } else {
            6 + index as u8
        };
    }
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Qinglan {
    #[serde(default)]
    pub banner: league::Banner,
    #[serde(default)]
    market: commerce::Market,
    #[serde(default)]
    tales: VecDeque<tales::Tale>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<crate::guild::Guild>,
    #[serde(default)]
    chief: u32,
    #[serde(default)]
    bonds: Vec<society::Bond>,
    #[serde(default)]
    pub land: Land,
    #[serde(default)]
    retired: VecDeque<evolution::Ancestor>,
    #[serde(default)]
    next_id: u32,
    disciples: Vec<Disciple>,
    water: u8,
    herbs: u8,
    pills: u64,
    #[serde(default = "full_spring")]
    spring: u8,
    #[serde(default)]
    dry: bool,
    #[serde(default)]
    events: VecDeque<Event>,
    #[serde(default)]
    milestones: VecDeque<Event>,
}
fn full_spring() -> u8 {
    3
}

// Each spring charge can supply a single trip to the field or one retreat.
// Check stocks at completion; another disciple may have arrived first.
fn retreat(
    d: &mut Disciple,
    protects_field: bool,
    spring: &mut u8,
    water: &mut u8,
    pills: &mut u64,
) -> &'static str {
    if *spring == 0 {
        return "泉水已被取走，暂缓筑基，护脉丹留在药庐。";
    }
    if *pills == 0 && d.life.pouch == 0 {
        return "护脉丹已被同门取用，暂缓筑基。";
    }
    if protects_field && !d.yielded && *water <= 3 && *spring == 1 {
        *spring -= 1;
        *water += 3;
        d.yielded = true;
        return "见灵田缺水，让出最后一份泉水灌田，推迟筑基。";
    }
    *spring -= 1;
    cultivation::pay(&mut d.life.pouch, pills, 1);
    d.founded = true;
    d.life.path.push(format!("{}岁筑基。", d.life.age));
    if d.yielded {
        "上次让泉救田，今日以一份泉水、一枚丹药筑基。"
    } else if *spring == 0 && *water <= 2 {
        "以最后一份泉水和一枚丹药筑基，灵田要等下一次回泉。"
    } else {
        "借一份泉水与一枚护脉丹，筑基成功。"
    }
}
impl Qinglan {
    pub fn gift(&self) -> u8 {
        self.herbs.min(2)
    }
    pub fn quiet(&self) -> Scenery<'_> {
        Scenery {
            danger: self.guild.as_ref().map(|g| g.danger),
            quest: self.guild.as_ref().map(|g| g.quest),
            land: &self.land,
            disciples: self
                .disciples
                .iter()
                .map(|d| Figure {
                    x: d.x,
                    target: d.target,
                    origin: d.origin,
                    task: d.task,
                    founded: d.founded,
                    life: SpriteState {
                        nature: &d.life.nature,
                        duty: d.life.duty,
                        merit: d.life.merit,
                        appearance: d.life.appearance,
                        stage: d.life.stage,
                        away: d.life.away,
                        uid: d.life.uid,
                        omen_until: d.life.omen_until,
                    },
                })
                .collect(),
            spring: self.spring,
            events: [],
            milestones: [],
        }
    }
}
#[derive(Serialize, Clone)]
pub struct Scenery<'a> {
    danger: Option<u32>,
    quest: Option<usize>,
    land: &'a Land,
    disciples: Vec<Figure<'a>>,
    spring: u8,
    events: [(); 0],
    milestones: [(); 0],
}
#[derive(Serialize, Clone)]
struct Figure<'a> {
    x: i32,
    target: i32,
    origin: Option<i32>,
    task: Task,
    founded: bool,
    life: SpriteState<'a>,
}
#[derive(Serialize, Clone)]
struct SpriteState<'a> {
    nature: &'a str,
    duty: usize,
    merit: u32,
    uid: u32,
    appearance: u32,
    stage: u8,
    away: bool,
    omen_until: u64,
}
impl Default for Qinglan {
    fn default() -> Self {
        use Task::*;
        Self {
            land: Land::default(),
            banner: Default::default(),
            market: Default::default(),
            tales: VecDeque::new(),
            guild: None,
            chief: 0,
            bonds: vec![],
            next_id: 6,
            retired: VecDeque::new(),
            disciples: vec![
                Disciple::new("许照", 113, 采药),
                Disciple::new("陆遥", 194, 取水),
                Disciple::new("沈微", 343, 研读),
                Disciple::new("叶青", 441, 炼丹),
                Disciple::new("白露", 557, 打坐),
            ],
            water: 3,
            herbs: 1,
            pills: 0,
            spring: full_spring(),
            dry: false,
            events: VecDeque::new(),
            milestones: VecDeque::new(),
        }
    }
}
impl Rules for Qinglan {
    const ID: &'static str = "qinglan";
    const VERSION: u32 = 3;
    fn advance(&mut self, tick: u64) {
        use Task::*;
        if self.disciples.is_empty() {
            return;
        }
        self.evolve(tick);
        self.dry = (tick / 180) % 2 == 1;
        if self.dry && tick.is_multiple_of(30) {
            self.water = self.water.saturating_sub(1);
        }
        if self.dry && tick.is_multiple_of(60) && !self.land.sites.iter().any(|s| s.kind == "pond")
        {
            self.spring = self.spring.saturating_sub(1);
        }
        if tick.is_multiple_of(if self.dry { 90 } else { 24 }) {
            self.spring = (self.spring + 1).min(3);
        }
        for (i, d) in self.disciples.iter_mut().enumerate() {
            if d.life.away {
                continue;
            }
            if d.x != d.target {
                d.x += (d.target - d.x).clamp(-8, 8);
                continue;
            }
            d.left = d.left.saturating_sub(1);
            if d.left > 0 {
                continue;
            }
            let was_yielded = d.yielded;
            let promise = d.pledged;
            let uid = d.life.uid;
            let wish = &mut d.life.wish;
            wish.init(self.land.seed, uid, false, &d.life.nature);
            let achieved = ((wish.route == 0 && d.task == 浇田)
                || (wish.route == 2 && d.task == 送药 && self.herbs < 5))
                && d.carrying
                || wish.route == 1 && d.task == 研读
                || wish.route == 3 && d.task == 炼丹 && self.herbs > 0;
            let result = match d.task {
                采药 if self.water > 0 && self.herbs < 5 => {
                    self.water -= 1;
                    d.carrying = true;
                    "采得一株青芝，田水减少一份。"
                }
                送药 if d.carrying => {
                    if self.herbs < 5 {
                        self.herbs += 1;
                    } else {
                        self.pills += 1;
                    }
                    d.carrying = false;
                    "把一株青芝交到了药庐。"
                }
                取水 if self.spring > 0 => {
                    self.spring -= 1;
                    d.carrying = true;
                    "从清泉挑起一担水。"
                }
                取水 => "泉眼暂时干涸，这趟未取到水。",
                闭关 => retreat(
                    d,
                    promise,
                    &mut self.spring,
                    &mut self.water,
                    &mut self.pills,
                ),
                浇田 if d.carrying => {
                    self.water = (self.water + 3).min(6);
                    d.carrying = false;
                    "把泉水引进灵田。"
                }
                炼丹 if self.herbs > 0 => {
                    self.herbs -= 1;
                    self.pills += 1;
                    "耗用一株青芝，炼成一枚护脉丹。"
                }
                小憩 => {
                    d.energy = 4;
                    "在居舍歇息，精力已恢复。"
                }
                研读 => "在经阁读完一节心法。",
                打坐 => "在云台行完一轮吐纳。",
                _ => "此行未能如愿，重新安排去处。",
            };
            let wish = &mut d.life.wish;
            let breakthrough = d.task == 闭关 && d.founded;
            if (breakthrough || d.yielded != was_yielded) && uid != 0 {
                if let Some(tale) = self.tales.iter_mut().find(|t| t.uid == uid && !t.finished) {
                    tale.step(tick, result, breakthrough);
                }
            }
            let mut log = |text: String, milestone: bool| {
                let entries = if milestone {
                    &mut self.milestones
                } else {
                    &mut self.events
                };
                entries.push_front(Event {
                    cue: breakthrough.then_some(air::Cue::筑基),
                    uid: d.life.uid,
                    actor: d.name.clone(),
                    tick,
                    who: i,
                    site: d.task.at(&self.land),
                    text,
                    milestone,
                });
                entries.truncate(if milestone { 90 } else { 60 });
            };
            log(
                result.into(),
                d.task == 闭关 && (d.founded || d.yielded != was_yielded),
            );
            let duty = if d.life.uid == 0 { i } else { d.life.duty };
            if achieved {
                if let Some(msg) = wish.record(self.land.seed, uid, false, &d.life.nature) {
                    log(msg, true)
                }
            }
            if !promise
                && !d.founded
                && d.task == 打坐
                && self.dry
                && self.water <= 2
                && (duty != 3 || d.life.nature == "重诺")
            {
                d.pledged = true;
                if uid != 0 {
                    tales::add(
                        &mut self.tales,
                        tales::Tale::begin(
                            uid,
                            &d.name,
                            tick,
                            None,
                            "一泉之约",
                            "药田缺水，许诺闭关时若只剩一份泉水便让给药田。",
                        ),
                    )
                }
                log(
                    "从云台望见缺水的药田，许诺筑基时若只剩一份泉水，愿先救田一次。".into(),
                    true,
                )
            }
            if d.founded && d.life.stage < 7 {
                if matches!(d.task, 研读 | 打坐) {
                    d.life.effort = (d.life.effort + 1).min(3)
                }
            } else if !d.founded && d.level < 13 {
                d.progress += match d.task {
                    研读 => 5,
                    打坐 => 7,
                    小憩 => 0,
                    _ => 4,
                };
                if d.progress >= 100 {
                    d.level += 1;
                    d.progress = if d.level == 13 { 0 } else { d.progress - 100 };
                    log(format!("气息渐稳，修至炼气{}层。", d.level), true);
                }
            }
            if d.task != 小憩 {
                d.energy = d.energy.saturating_sub(1)
            }
            let (next, why) = match duty {
                _ if d.carrying && d.task == 采药 => (送药, "青芝已经采下，要趁新鲜送到药庐。"),
                _ if d.carrying && d.task == 取水 => (浇田, "水已经挑好，先送到灵田。"),
                _ if d.energy == 0 => (小憩, "精力耗尽，先回居舍歇息。"),
                _ if d.founded
                    && d.life.stage < 7
                    && d.task != 打坐
                    && d.task != 研读
                    && (self.land.policy == "传功"
                        || roll(self.land.seed, tick + i as u64).is_multiple_of(3)) =>
                {
                    (研读, "趁今日空闲，研习功法以求进境。")
                }
                1 if self.land.policy == "护田" && self.water < 5 && self.spring > 0 => {
                    (取水, "奉掌门护田之命，先给灵田挑水。")
                }
                _ if d.level == 13
                    && !d.founded
                    && self.spring > 0
                    && (self.pills > 0 || d.life.pouch > 0)
                    && (d.life.uid == 0 || d.life.age >= 28) =>
                {
                    (闭关, "炼气圆满，泉水和丹药都有余，去云台闭关。")
                }
                _ if uid != 0
                    && roll(self.land.seed, tick + u64::from(uid) * 13) % 10 < 3
                    && wish.route == 0
                    && self.water < 5
                    && self.spring > 0 =>
                {
                    (取水, "想护住这一季的药田，先去挑水。")
                }
                _ if uid != 0 && wish.route == 1 && d.task != 研读 && duty >= 2 => {
                    (研读, "照自己的心愿，去经阁补完心法。")
                }
                _ if uid != 0
                    && wish.route == 2
                    && self.water > 1
                    && self.herbs < 4
                    && tick.is_multiple_of(3) =>
                {
                    (采药, "想给药庐多送一株青芝。")
                }
                _ if uid != 0 && wish.route == 3 && self.herbs > 0 && tick.is_multiple_of(3) => {
                    (炼丹, "想为同门备下护脉丹。")
                }
                0 if self.water > 0 && self.herbs < 5 => (采药, "田里有水，药庐也还放得下新药。"),
                1 if self.water < 5 && self.spring > 0 => {
                    (取水, "灵田水量不足五份，得再去挑一担。")
                }
                3 if self.herbs > 0 => (炼丹, "药庐有青芝可用，准备开炉。"),
                _ if d.task == 研读 => (打坐, "刚在经阁读过心法，去云台亲自试试。"),
                0 if self.water == 0 => (研读, "田水用尽，等水的工夫先读药谱。"),
                0 => (研读, "药庐已备足五株青芝，腾出时间读药谱。"),
                1 if self.spring == 0 => (研读, "泉眼暂时干涸，先去经阁等回泉。"),
                1 => (研读, "田水充足，今日有空去经阁。"),
                3 => (研读, "药庐缺青芝，先去经阁校对丹方。"),
                _ => (研读, "下一轮吐纳之前，先去经阁温习心法。"),
            };
            d.set(next, i, why, &self.land);
            let tier = self
                .land
                .sites
                .iter()
                .min_by_key(|s| (s.x - d.target).abs())
                .map_or(1, |s| s.tier);
            if d.life.uid != 0 {
                d.left = d.left.saturating_sub(tier - 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;
    #[test]
    fn no_overflow_or_stalled_production() {
        let mut w = World::<Qinglan>::default();
        for _ in 0..20000 {
            w.advance();
            assert!(w.state.herbs <= 5 && w.state.water <= 6);
            assert!(w.state.disciples.iter().all(|d| (80..=560).contains(&d.x)));
        }
        assert!(w.state.pills > 100);
        assert!(w.state.disciples.iter().all(|d| d.founded));
        assert!(
            w.state.disciples.iter().any(|d| d.yielded),
            "no voluntary irrigation"
        );
        assert_eq!(w.state.events.len(), 60);
        assert!(w
            .state
            .disciples
            .iter()
            .all(|d| d.level == 13 && !d.reason.is_empty()));
    }
    #[test]
    fn last_charge_has_two_possible_uses() {
        for protects in [true, false] {
            let mut d = Disciple::new("试", 504, Task::闭关);
            let (mut s, mut w, mut p) = (1, 1, 1);
            retreat(&mut d, protects, &mut s, &mut w, &mut p);
            assert_eq!(
                (s, w, p, d.founded),
                if protects {
                    (0, 4, 1, false)
                } else {
                    (0, 1, 0, true)
                }
            );
            if protects {
                retreat(&mut d, true, &mut s, &mut w, &mut p);
                assert!(!d.founded);
                assert_eq!(p, 1);
                s = 1;
                retreat(&mut d, true, &mut s, &mut w, &mut p);
                assert!(d.founded);
                assert_eq!((s, p), (0, 0));
            }
        }
    }
    #[test]
    fn reasons_and_results_are_tied_to_actual_choices() {
        let mut w = World::<Qinglan>::default();
        w.state.herbs = 0;
        w.state.water = 0;
        for _ in 0..12 {
            w.advance()
        }
        assert_eq!(w.state.pills, 0);
        assert!(w.state.disciples[3].reason.contains("缺青芝"));
        assert!(!w.state.events.iter().any(|e| e.text.contains("炼成")));
        for _ in 0..1500 {
            w.advance()
        }
        assert!(w.state.milestones.iter().any(|e| e.milestone));
        assert!(w.state.pills > 0);
    }
    #[test]
    fn save_restores_exact_path() {
        let mut a = World::<Qinglan>::default();
        for _ in 0..73 {
            a.advance()
        }
        let mut b: World<Qinglan> =
            serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        for _ in 0..500 {
            a.advance();
            b.advance()
        }
        assert_eq!(a, b);
    }
}
