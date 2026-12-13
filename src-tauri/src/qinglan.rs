use crate::world::Rules;
use serde::{Deserialize, Serialize};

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
        }
    }
    fn set(&mut self, task: Task, index: usize) {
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
        }
    }
}
impl Rules for Qinglan {
    const ID: &'static str = "qinglan";
    const VERSION: u32 = 1;
    fn advance(&mut self) {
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
            match d.task {
                采药 if self.water > 0 => {
                    self.water -= 1;
                    d.carrying = true
                }
                送药 if d.carrying => {
                    self.herbs += 1;
                    d.carrying = false
                }
                取水 => d.carrying = true,
                浇田 if d.carrying => {
                    self.water = (self.water + 3).min(6);
                    d.carrying = false
                }
                炼丹 if self.herbs > 0 => {
                    self.herbs -= 1;
                    self.pills += 1
                }
                小憩 => d.energy = 4,
                _ => {}
            }
            if d.task != 小憩 {
                d.energy = d.energy.saturating_sub(1)
            }
            let next = match i {
                0 if d.carrying => 送药,
                1 if d.carrying => 浇田,
                _ if d.energy == 0 => 小憩,
                0 if self.water > 0 && self.herbs < 5 => 采药,
                1 if self.water < 5 => 取水,
                3 if self.herbs > 0 => 炼丹,
                _ if d.task == 研读 => 打坐,
                _ => 研读,
            };
            d.set(next, i)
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
