use crate::world::Rules;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
enum Task {
    采药,
    送药,
    炼丹,
    研读,
    打坐,
    取水,
    浇田,
    小憩,
}

impl Task {
    fn destination(self) -> i32 {
        match self {
            Self::采药 => 141,
            Self::送药 => 378,
            Self::炼丹 => 410,
            Self::研读 => 288,
            Self::打坐 => 504,
            Self::取水 => 227,
            Self::浇田 => 163,
            Self::小憩 => 96,
        }
    }
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Disciple {
    name: String,
    x: i32,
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
}
fn first_level() -> u8 {
    1
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
struct Event {
    tick: u64,
    who: usize,
    site: i32,
    text: String,
    milestone: bool,
}
impl Disciple {
    fn new(name: &str, x: i32, task: Task) -> Self {
        Self {
            name: name.into(),
            x,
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
        }
    }
    fn set(&mut self, task: Task, index: usize, reason: &str) {
        self.reason = reason.into();
        self.task = task;
        self.target = task.destination() + index as i32 * 4 - 8;
        self.left = 6 + index as u8;
    }
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Qinglan {
    disciples: [Disciple; 5],
    water: u8,
    herbs: u8,
    pills: u64,
    #[serde(default)]
    events: VecDeque<Event>,
    #[serde(default)]
    milestones: VecDeque<Event>,
}
impl Qinglan {
    pub fn omit_journal(&mut self) {
        self.events.clear();
        self.milestones.clear();
    }
}
impl Default for Qinglan {
    fn default() -> Self {
        use Task::*;
        Self {
            disciples: [
                Disciple::new("许照", 113, 采药),
                Disciple::new("陆遥", 194, 取水),
                Disciple::new("沈微", 343, 研读),
                Disciple::new("叶青", 441, 炼丹),
                Disciple::new("白露", 557, 打坐),
            ],
            water: 3,
            herbs: 1,
            pills: 0,
            events: VecDeque::new(),
            milestones: VecDeque::new(),
        }
    }
}
impl Rules for Qinglan {
    const ID: &'static str = "qinglan";
    const VERSION: u32 = 2;
    fn advance(&mut self, tick: u64) {
        use Task::*;
        for (i, d) in self.disciples.iter_mut().enumerate() {
            if d.x != d.target {
                d.x += (d.target - d.x).clamp(-8, 8);
                continue;
            }
            d.left = d.left.saturating_sub(1);
            if d.left > 0 {
                continue;
            }
            let result = match d.task {
                采药 if self.water > 0 => {
                    self.water -= 1;
                    d.carrying = true;
                    "采得一株青芝，田水减少一份。"
                }
                送药 if d.carrying => {
                    self.herbs += 1;
                    d.carrying = false;
                    "把一株青芝交到了药庐。"
                }
                取水 => {
                    d.carrying = true;
                    "从清泉挑起一担水。"
                }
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
            let mut log = |text: String, milestone: bool| {
                let entries = if milestone {
                    &mut self.milestones
                } else {
                    &mut self.events
                };
                entries.push_front(Event {
                    tick,
                    who: i,
                    site: d.task.destination(),
                    text,
                    milestone,
                });
                entries.truncate(60);
            };
            log(result.into(), false);
            if d.level < 9 {
                d.progress += match d.task {
                    研读 => 10,
                    打坐 => 16,
                    小憩 => 0,
                    _ => 6,
                };
                if d.progress >= 100 {
                    d.level += 1;
                    d.progress = if d.level == 9 { 0 } else { d.progress - 100 };
                    log(format!("气息渐稳，修至炼气{}层。", d.level), true);
                }
            }
            if d.task != 小憩 {
                d.energy = d.energy.saturating_sub(1)
            }
            let (next, why) = match i {
                0 if d.carrying => (送药, "青芝已经采下，要趁新鲜送到药庐。"),
                1 if d.carrying => (浇田, "水已经挑好，先送到灵田。"),
                _ if d.energy == 0 => (小憩, "精力耗尽，先回居舍歇息。"),
                0 if self.water > 0 && self.herbs < 5 => (采药, "田里有水，药庐也还放得下新药。"),
                1 if self.water < 5 => (取水, "灵田水量不足五份，得再去挑一担。"),
                3 if self.herbs > 0 => (炼丹, "药庐有青芝可用，准备开炉。"),
                _ if d.task == 研读 => (打坐, "刚在经阁读过心法，去云台亲自试试。"),
                0 if self.water == 0 => (研读, "田水用尽，等水的工夫先读药谱。"),
                0 => (研读, "药庐已备足五株青芝，腾出时间读药谱。"),
                1 => (研读, "田水充足，今日有空去经阁。"),
                3 => (研读, "药庐缺青芝，先去经阁校对丹方。"),
                _ => (研读, "下一轮吐纳之前，先去经阁温习心法。"),
            };
            d.set(next, i, why)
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
        assert_eq!(w.state.events.len(), 60);
        assert!(w
            .state
            .disciples
            .iter()
            .all(|d| d.level == 9 && !d.reason.is_empty()));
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
        for _ in 0..500 {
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
