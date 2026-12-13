use super::*;
use crate::atlas::Realm;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Accord {
    pub a: usize,
    pub b: usize,
    eras: [u32; 2],
    pub score: i32,
    pub label: String,
    pub tick: u64,
    pub news: String,
}
impl Accord {
    pub fn connects(&self, x: usize, y: usize) -> bool {
        (self.a == x && self.b == y) || (self.a == y && self.b == x)
    }
    fn live(&self, lands: &[Qinglan]) -> bool {
        [self.a, self.b].into_iter().zip(self.eras).all(|(i, era)| {
            lands
                .get(i)
                .is_some_and(|r| !r.land.dormant() && r.land.era == era)
        })
    }
}
pub fn affinity(edges: &[Accord], x: usize, y: usize) -> i32 {
    edges
        .iter()
        .find(|e| e.connects(x, y))
        .map_or(0, |e| e.score)
}
impl Realm {
    pub fn diplomacy(&mut self, tick: u64) {
        self.accords.retain(|p| p.live(&self.regions));
        let n = self.regions.len();
        let a = (tick / 240) as usize % n;
        let b = (a + 1 + roll(self.seed, tick + 83) as usize % (n - 1)) % n;
        let dry = self.regions[a].water == 0 || self.regions[b].water == 0;
        let rivalry = roll(self.seed, tick + 995) % 100 < if dry { 55 } else { 28 };
        self.exchange(tick, a, b, rivalry);
    }
    fn exchange(&mut self, tick: u64, a: usize, b: usize, rivalry: bool) {
        if self.regions[a].land.dormant() || self.regions[b].land.dormant() {
            return;
        }
        let found = self.accords.iter().position(|p| p.connects(a, b));
        let idx = found.unwrap_or_else(|| {
            self.accords.push(Accord {
                a,
                b,
                eras: [self.regions[a].land.era, self.regions[b].land.era],
                score: 0,
                label: String::new(),
                news: String::new(),
                tick,
            });
            self.accords.len() - 1
        });
        let edge = &mut self.accords[idx];
        let (left, right) = self.regions.split_at_mut(a.max(b));
        let (x, y) = if a < b {
            (&mut left[a], &mut right[0])
        } else {
            (&mut right[0], &mut left[b])
        };
        let origin = &x.land.name;
        let dest = &y.land.name;
        let same = x.land.owner.is_some() && x.land.owner == y.land.owner;
        let desc = if let (Some(g), Some(h)) = (&mut x.guild, &mut y.guild) {
            if rivalry {
                edge.score = (edge.score - 3).max(-9);
                g.danger = (g.danger + 1).min(10);
                h.danger = (h.danger + 1).min(10);
                format!("{origin}与{dest}争夺航路，巡防松懈，两地兽患各增一")
            } else {
                edge.score = (edge.score + 2).min(9);
                if edge.score >= 5 && g.gold.abs_diff(h.gold) >= 15 {
                    let (rich, poor, from, to) = if g.gold > h.gold {
                        (g, h, origin, dest)
                    } else {
                        (h, g, dest, origin)
                    };
                    rich.gold -= 10;
                    poor.gold += 10;
                    format!("{from}向盟友{to}送去十金")
                } else {
                    let income = if g.danger.max(h.danger) >= 7 { 1 } else { 4 };
                    g.gold += income;
                    h.gold += income;
                    x.land.ties = (x.land.ties + 2).min(100);
                    y.land.ties = (y.land.ties + 2).min(100);
                    format!("{origin}与{dest}互市，两地各入{income}金")
                }
            }
        } else if rivalry && !same {
            edge.score = (edge.score - 3).max(-9);
            x.land.renown = (x.land.renown - 2).max(0);
            y.land.renown = (y.land.renown - 2).max(0);
            format!("{origin}与{dest}争夺水源，双方声望各减二")
        } else {
            edge.score = (edge.score + 2).min(9);
            if edge.score >= 5 && x.pills >= 4 && y.pills < 3 {
                x.pills -= 2;
                y.pills += 2;
                format!("{origin}支援{dest}两枚护脉丹")
            } else if x.pills > 0 && y.herbs > 0 && x.herbs < 8 {
                x.pills -= 1;
                y.pills += 1;
                y.herbs -= 1;
                x.herbs += 1;
                format!("{origin}向{dest}以一丹换一株药材")
            } else {
                x.land.ties = (x.land.ties + 1).min(100);
                y.land.ties = (y.land.ties + 1).min(100);
                format!("{origin}与{dest}互派使者，双方交情各增一")
            }
        };
        edge.label = match edge.score {
            5.. => "盟友",
            1..=4 => "友好",
            ..=-4 => "交恶",
            -3..=-1 => "紧张",
            _ => "中立",
        }
        .into();
        edge.tick = tick;
        let msg = format!("{desc}，两地关系为{}。", edge.label);
        edge.news = msg.clone();
        x.public_record(tick, x.land.coord(0), msg.clone());
        y.public_record(tick, y.land.coord(0), msg.clone());
        self.note(tick, a, msg);
    }
}
impl Qinglan {
    pub(super) fn specialty(&mut self, tick: u64) {
        if !tick.is_multiple_of(1200) {
            return;
        }
        let msg = match self.land.kind.as_str() {
            "王朝" => {
                self.water = 6;
                "开仓修渠，田水补满。"
            }
            "妖族" => {
                self.herbs = (self.herbs + 2).min(9);
                "灵兽衔芝归来，药材添至多两株。"
            }
            "世家" => {
                self.pills += 2;
                "商队归庄，公库入丹两枚。"
            }
            "分峰" => {
                self.spring = 3;
                "融雪入涧，灵泉回满。"
            }
            _ => {
                self.land.renown = (self.land.renown + 2).min(100);
                "山门讲道，声望提升。"
            }
        };
        self.public_record(tick, self.land.coord(0), msg.into())
    }
}
#[test]
fn treaties_have_cost_and_end_with_settlement() {
    let mut w = Realm::default();
    w.regions[0].pills = 12;
    w.regions[5].herbs = 4;
    let before = w.regions[0].pills + w.regions[5].pills;
    for i in 1..=3 {
        w.exchange(i, 0, 5, false)
    }
    assert_eq!(w.accords[0].label, "盟友");
    assert_eq!(w.regions[0].pills + w.regions[5].pills, before);
    for i in 4..=7 {
        w.exchange(i, 5, 0, true)
    }
    assert_eq!(w.accords[0].label, "交恶");
    assert_eq!(w.accords.len(), 1);
    w.regions[5].land.era += 1;
    w.diplomacy(240);
    assert_eq!(affinity(&w.accords, 0, 5), 0);
}
