use super::*;
use crate::atlas::Realm;
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Banner {
    pub leader: Option<usize>,
    pub since: u64,
    pub power: u32,
    pub tension: u8,
    pub transfers: u32,
    pub last: String,
    era: u32,
    leader_era: u32,
}
impl Realm {
    pub fn councils(&mut self, tick: u64) {
        if !tick.is_multiple_of(240) {
            return;
        }
        for r in &mut self.regions {
            if r.land.dormant() || r.banner.era != r.land.era {
                r.banner = Banner {
                    era: r.land.era,
                    ..Default::default()
                }
            }
            if r.land.dormant() {
                continue;
            }
            r.banner.power = (r.land.population.min(360) / 12
                + r.land.renown.clamp(0, 100) as u32 / 2
                + r.market.treasury.min(100) / 5)
                .saturating_sub(
                    r.market.shortage.min(10) * 2 + r.guild.as_ref().map_or(0, |g| g.danger * 2),
                );
        }
        let n = self.regions.len();
        let mut left = vec![false; n];
        for (i, leaving) in left.iter_mut().enumerate() {
            let Some(j) = self.regions[i].banner.leader else {
                continue;
            };
            let affinity = accord::affinity(&self.accords, i, j);
            let a = &self.regions[i];
            let b = &self.regions[j];
            let lost = b.land.dormant() || a.banner.leader_era != b.land.era;
            let strongest = a.banner.power > b.banner.power + 6;
            let discontent =
                affinity < 0 || strongest || b.market.treasury < 3 || a.market.shortage >= 2;
            let stress = if discontent {
                a.banner.tension.saturating_add(1)
            } else {
                a.banner.tension.saturating_sub(1)
            };
            let (town, head) = (a.land.name.clone(), b.land.name.clone());
            let treaty = if self.fantasy() {
                "商路同盟"
            } else {
                "山河盟"
            };
            if lost || stress >= 3 || affinity <= -4 {
                let why = if lost {
                    "盟主易代"
                } else if strongest {
                    "羽翼渐丰"
                } else {
                    "盟内失和"
                };
                let t = &mut self.regions[i].banner;
                t.leader = None;
                t.since = tick;
                t.tension = 0;
                let msg = format!("{town}因{why}退出{head}的{treaty}，重掌本地商路。");
                t.last = msg.clone();
                *leaving = true;
                self.record(tick, i, msg);
                continue;
            }
            self.regions[i].banner.tension = stress;
            let (payer, recipient, reason) = if a_needs_help(&self.regions[i]) {
                (j, i, "赈济")
            } else {
                (i, j, "分摊会费")
            };
            if self.regions[payer].market.treasury >= 4 {
                self.regions[payer].market.treasury -= 3;
                self.regions[recipient].market.treasury += 3;
                self.regions[i].banner.transfers += 1;
                let msg = format!(
                    "{}向{}{reason}三钱。",
                    self.regions[payer].land.name, self.regions[recipient].land.name
                );
                self.regions[i].banner.last = msg.clone();
                self.regions[j].banner.last = msg;
                if recipient == i {
                    if let Some(g) = self.regions[i].guild.as_mut() {
                        g.danger = g.danger.saturating_sub(1)
                    } else {
                        self.regions[i].spring = (self.regions[i].spring + 1).min(3)
                    }
                }
            }
        }
        // One invitation per year. A leader cannot itself be a member.
        let mut invitation = None;
        for e in &self.accords {
            if e.score < 2 {
                continue;
            }
            let (i, j) = if self.regions[e.a].banner.power <= self.regions[e.b].banner.power {
                (e.a, e.b)
            } else {
                (e.b, e.a)
            };
            let a = &self.regions[i];
            let b = &self.regions[j];
            if !left[i]
                && !left[j]
                && a.banner.leader.is_none()
                && b.banner.leader.is_none()
                && !a.land.dormant()
                && !b.land.dormant()
                && !self.regions.iter().any(|r| r.banner.leader == Some(i))
                && b.banner.power >= a.banner.power + 3
                && b.market.treasury >= 6
            {
                let score = e.score as u32 + b.banner.power - a.banner.power;
                invitation = invitation.max(Some((score, i, j)))
            }
        }
        if let Some((_, i, j)) = invitation {
            let era = self.regions[j].land.era;
            let label = if self.fantasy() {
                "商路同盟"
            } else {
                "山河盟"
            };
            let msg = format!(
                "{}加入{}的{label}，盟主拨六钱开通商路。",
                self.regions[i].land.name, self.regions[j].land.name
            );
            self.regions[j].market.treasury -= 6;
            self.regions[i].market.treasury += 6;
            let t = &mut self.regions[i].banner;
            t.leader = Some(j);
            t.since = tick;
            t.leader_era = era;
            t.last = msg.clone();
            self.regions[j].banner.last = msg.clone();
            self.record(tick, i, msg)
        }
    }
}
fn a_needs_help(r: &Qinglan) -> bool {
    r.market.shortage > 0
        || r.market.treasury < 12
        || r.guild.as_ref().is_some_and(|g| g.danger >= 7)
}
#[test]
fn alliances_expand_and_survive_without_cycles() {
    for star in [true, false] {
        let mut w = crate::Save::new_campaign(7102, star);
        let mut alliances = 0;
        let mut splits = 0;
        for _ in 0..240 * 150 {
            w.advance();
            if w.tick.is_multiple_of(240) {
                for (i, r) in w.state.regions.iter().enumerate() {
                    if let Some(j) = r.banner.leader {
                        alliances += 1;
                        assert_ne!(i, j);
                        assert!(w.state.regions[j].banner.leader.is_none());
                        assert!(!w.state.regions[j].land.dormant())
                    } else if r.banner.since == w.tick {
                        splits += 1
                    }
                }
            }
        }
        assert!(alliances > 0 && splits > 0)
    }
}
