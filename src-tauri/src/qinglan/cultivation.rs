use super::*;
pub const RANKS: [&str; 8] = [
    "筑基", "结丹", "元婴", "化神", "炼虚", "合体", "大乘", "真仙",
];
// Annual attainment, minimum residence and medicine required to leave this rank.
pub const NEED: [u32; 8] = [640, 1750, 3550, 7600, 13000, 21000, 32000, 0];
pub const YEARS: [u32; 8] = [45, 125, 265, 540, 950, 1500, 2200, 0];
pub const COST: [u64; 8] = [2, 4, 8, 12, 16, 24, 36, 0];
pub const SPAN: [u32; 8] = [220, 500, 1050, 2100, 0, 100000, 0, 0];

impl Qinglan {
    pub(super) fn birthday(&mut self, i: usize, tick: u64) {
        let d = &mut self.disciples[i];
        let seed = self.land.seed;
        let l = &mut d.life;
        l.age = l.age.saturating_add(1);
        let effort = std::mem::take(&mut l.effort);
        let stage = l.stage as usize;
        let span = if d.founded {
            SPAN[stage]
        } else {
            85 + u32::from(l.talent) * 2
        };
        if span != 0 && l.age >= span && !l.away {
            self.succession(i, tick, false);
            return;
        }
        if !d.founded || stage == 7 {
            return;
        }
        l.years += 1;
        let rate = u32::from(l.talent)
            + u32::from(l.nature == "勤修")
            + effort.min(3)
            + u32::from(self.land.policy == "传功") * 2
            + u32::from(self.land.sites.iter().any(|s| s.kind == "stele"));
        l.merit = (l.merit + rate).min(NEED[stage]);
        if l.away {
            return;
        }
        let site = d.x;
        let fate = tick + u64::from(l.uid) * 97;
        if stage >= 4 && l.years.is_multiple_of(500) {
            l.omen_until = tick + 20;
            let shield = l.pouch + self.pills >= 3;
            let danger = if shield { 6 } else { 32 };
            if shield {
                pay(&mut l.pouch, &mut self.pills, 3)
            }
            if roll(seed, fate + 1) % 100 < danger {
                self.succession(i, tick, true);
            } else {
                self.mark(
                    tick,
                    i,
                    site,
                    if shield {
                        "耗三丹渡过五百年大天劫。"
                    } else {
                        "无丹护体，险渡五百年大天劫。"
                    }
                    .into(),
                );
                self.highlight(air::Cue::天劫);
            }
            return;
        }
        if l.years < YEARS[stage] || l.merit < NEED[stage] || l.pouch + self.pills < COST[stage] {
            return;
        }
        pay(&mut l.pouch, &mut self.pills, COST[stage]);
        l.omen_until = tick + 20;
        l.attempts += 1;
        let chance = (62 + u32::from(l.talent) * 4).saturating_sub(stage as u32 * 6);
        let msg = if roll(seed, fate) % 100 >= chance {
            l.merit = l.merit * 4 / 5;
            d.energy = 0;
            format!(
                "{}岁冲击{}未成，耗{}丹，保留八成积累。",
                l.age,
                RANKS[stage + 1],
                COST[stage]
            )
        } else {
            l.stage += 1;
            l.years = 0;
            l.merit = 0;
            if l.method.is_empty() {
                l.method = style(seed, l.uid)
            }
            let msg = format!(
                "{}岁晋入{}，耗{}丹，精研《{}》。",
                l.age,
                RANKS[stage + 1],
                COST[stage],
                l.method
            );
            l.path.push(msg.clone());
            msg
        };
        self.mark(tick, i, site, msg);
        self.highlight(air::Cue::破境);
    }
}

pub(super) fn pay(private: &mut u64, public: &mut u64, cost: u64) {
    let own = (*private).min(cost);
    *private -= own;
    *public -= cost - own;
}
