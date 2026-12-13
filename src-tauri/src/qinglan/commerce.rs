use super::*;
use crate::atlas::Realm;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Market {
    pub stock: [u32; 2],
    pub price: [u32; 2],
    pub specialty: usize,
    pub treasury: u32,
    pub shortage: u32,
    pub deliveries: u32,
    pub log: VecDeque<(u64, String)>,
}
impl Default for Market {
    fn default() -> Self {
        Self {
            stock: [6; 2],
            price: [4; 2],
            specialty: 0,
            treasury: 30,
            shortage: 0,
            deliveries: 0,
            log: VecDeque::new(),
        }
    }
}
impl Market {
    fn write(&mut self, tick: u64, msg: String) {
        self.log.push_front((tick, msg));
        self.log.truncate(6)
    }
    fn quote(&mut self) {
        self.price = self.stock.map(|n| 10 - n.min(9))
    }
}
impl Qinglan {
    fn harvest(&mut self, tick: u64, index: usize) {
        let m = &mut self.market;
        let local = match self.land.kind.as_str() {
            "王都" | "森庭" | "花都" | "王朝" | "妖族" => 0,
            "矿堡" | "龙岭" | "夜港" | "世家" | "分峰" => 1,
            _ => index % 2,
        };
        m.specialty = local;
        let disruption = self
            .guild
            .as_ref()
            .map_or(self.dry && self.water < 2, |g| g.danger >= 7);
        let demand = if self.land.population >= 500 { 4 } else { 3 };
        let season = tick / 60;
        for (k, stock) in m.stock.iter_mut().enumerate() {
            let output = if local == k {
                demand + 2 + u32::from(self.land.sites[2].tier)
            } else {
                demand - 1 + roll(self.land.seed, season + 833) % 2
            };
            *stock = (*stock + output)
                .saturating_sub(u32::from(disruption))
                .min(18);
        }
        if m.treasury < 150 {
            m.treasury = (m.treasury + 3).min(150);
        }
        m.quote()
    }
    fn consume(&mut self, tick: u64) {
        let m = &mut self.market;
        let demand = if self.land.population >= 500 { 4 } else { 3 };
        let scarce = m.stock.iter().any(|&n| n < demand);
        m.stock = m.stock.map(|n| n.saturating_sub(demand));
        if scarce {
            m.shortage += 1;
            if m.shortage == 1 {
                m.write(tick, "市集缺货，商队正寻找货源。".into())
            }
            if m.shortage.is_multiple_of(4) {
                let result = if let Some(g) = &mut self.guild {
                    g.danger = (g.danger + 1).min(10);
                    "巡防缺补给，兽患加一"
                } else {
                    self.land.renown = (self.land.renown - 1).max(0);
                    "商旅离开，声望减一"
                };
                m.write(tick, format!("连续缺货 {} 季，{result}。", m.shortage))
            }
        } else {
            if m.shortage > 0 {
                m.write(tick, "货物补齐，市集重新开张。".into())
            }
            m.shortage = 0;
            if tick.is_multiple_of(240) && m.treasury >= 18 {
                m.treasury -= 6;
                let text = if let Some(g) = &mut self.guild {
                    g.gold += 3;
                    "拨给公会三金"
                } else {
                    self.herbs = (self.herbs + 1).min(9);
                    "采买一株青芝"
                };
                m.write(tick, format!("市库支出六钱，{text}。"))
            }
        }
        m.quote()
    }
}
fn deliver(from: &mut Qinglan, to: &mut Qinglan, tick: u64, relation: i32) -> Option<String> {
    if from.land.dormant() || to.land.dormant() || relation <= -4 {
        return None;
    }
    let k = from.market.specialty;
    if from.market.stock[k] < 8 || to.market.stock[k] >= 6 {
        return None;
    }
    let unit = ((from.market.price[k] + to.market.price[k]) / 2)
        .saturating_sub(u32::from(relation >= 5))
        .max(1);
    let count = (to.market.treasury / unit)
        .min(3)
        .min(from.market.stock[k] - 5);
    if count == 0 {
        return None;
    }
    let cost = count * unit;
    from.market.stock[k] -= count;
    to.market.stock[k] += count;
    from.market.treasury += cost;
    to.market.treasury -= cost;
    from.market.deliveries += 1;
    to.market.deliveries += 1;
    from.market.quote();
    to.market.quote();
    let goods = if from.guild.is_some() {
        ["干粮", "晶石"]
    } else {
        ["药种", "玉砂"]
    };
    let msg = format!(
        "{}送往{} · {} ×{count}，合计{cost}钱。",
        from.land.name, to.land.name, goods[k]
    );
    for m in [&mut from.market, &mut to.market] {
        m.write(tick, msg.clone())
    }
    Some(msg)
}
impl Realm {
    pub fn markets(&mut self, tick: u64) {
        if !tick.is_multiple_of(60) {
            return;
        }
        let n = self.regions.len();
        for (i, r) in self.regions.iter_mut().enumerate() {
            if !r.land.dormant() {
                r.harvest(tick, i)
            }
        }
        // Rotate the start and supplier order so an early town cannot monopolize supplies.
        let season = (tick / 60) as usize;
        let mut report = None;
        for step in 0..n {
            let dest = (step + season) % n;
            for offset in 0..n {
                let source = (dest + 1 + season + offset) % n;
                if source == dest {
                    continue;
                }
                let score = accord::affinity(&self.accords, source, dest);
                let (l, r) = self.regions.split_at_mut(source.max(dest));
                let (from, to) = if source < dest {
                    (&mut l[source], &mut r[0])
                } else {
                    (&mut r[0], &mut l[dest])
                };
                if let Some(msg) = deliver(from, to, tick, score) {
                    report = Some((dest, msg));
                    break;
                }
            }
        }
        for r in &mut self.regions {
            if !r.land.dormant() {
                r.consume(tick)
            }
        }
        if let Some((i, msg)) = report {
            self.note(tick, i, msg)
        }
    }
}
#[test]
fn deliveries_conserve_money_and_goods_and_obey_embargo() {
    let mut w = Realm::default();
    let (a, b) = w.regions.split_at_mut(1);
    let (x, y) = (&mut a[0], &mut b[0]);
    x.market.stock[0] = 12;
    y.market.stock[0] = 1;
    assert!(deliver(x, y, 60, -4).is_none());
    assert!(deliver(x, y, 60, 5).is_some());
    assert_eq!(x.market.stock[0] + y.market.stock[0], 13);
    assert_eq!(x.market.treasury + y.market.treasury, 60);
    assert!(y.market.price[0] > x.market.price[0]);
}
#[test]
fn trade_and_shortages_have_effects_in_both_settings() {
    for star in [true, false] {
        let mut w = crate::Save::new_campaign(920, star);
        for _ in 0..2400 {
            w.advance()
        }
        assert!(w.state.regions.iter().any(|r| r.market.deliveries > 0));
        let r = &mut w.state.regions[0];
        r.market.stock = [0, 0];
        r.market.shortage = 3;
        r.consume(2460);
        assert_eq!(r.market.shortage, 4);
        assert!(r.market.log.len() <= 6)
    }
}
