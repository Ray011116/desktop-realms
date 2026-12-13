use super::*;

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Bond {
    a: u32,
    b: u32,
    score: i8,
    pub label: String,
    pub since: u64,
}
impl Bond {
    fn includes(&self, id: u32) -> bool {
        self.a == id || self.b == id
    }
}
impl Qinglan {
    pub(super) fn forget(&mut self, uid: u32) {
        self.bonds.retain(|b| !b.includes(uid));
    }
    pub fn offices(&mut self, tick: u64) {
        if self.disciples.is_empty() {
            return;
        }
        let incumbent = self.disciples.iter().position(|d| d.life.uid == self.chief);
        let head = incumbent.unwrap_or_else(|| {
            self.disciples
                .iter()
                .enumerate()
                .max_by_key(|(_, d)| (d.life.stage, d.founded, d.level, d.life.age, d.life.talent))
                .unwrap()
                .0
        });
        let old = self.chief;
        self.chief = self.disciples[head].life.uid;
        let title = match self.land.kind.as_str() {
            "王朝" => "君主",
            "妖族" => "族长",
            "世家" => "家主",
            "分峰" => "峰主",
            _ => "宗主",
        };
        for (i, d) in self.disciples.iter_mut().enumerate() {
            let office = if i == head {
                title
            } else if d.life.stage > 0 {
                "长老"
            } else if d.life.mentor == self.chief {
                "亲传"
            } else if d.founded {
                "内门"
            } else {
                "外门"
            };
            if d.life.office != office {
                d.life.office = office.into()
            }
        }
        if old != 0 && incumbent.is_none() {
            self.mark(
                tick,
                head,
                self.land.coord(3),
                format!("经同门推举，接任{title}。"),
            );
        }
    }
    pub(super) fn gathering(&mut self, tick: u64) {
        self.offices(tick);
        let n = self.disciples.len();
        let a = roll(self.land.seed, tick + 542) as usize % n;
        let b = (a + 1 + roll(self.land.seed, tick + 612) as usize % (n - 1)) % n;
        self.meet(tick, a, b)
    }
    fn meet(&mut self, tick: u64, a: usize, b: usize) {
        let left = &self.disciples[a];
        let right = &self.disciples[b];
        if left.life.away || right.life.away {
            return;
        }
        let (x, y) = (left.life.uid, right.life.uid);
        let family = related(left, right);
        let kin = left.life.mentor == y || right.life.mentor == x;
        let close = left.life.nature == right.life.nature || kin;
        let adults = left.life.age >= 20 && right.life.age >= 20;
        let single = !self
            .bonds
            .iter()
            .any(|e| e.label == "道侣" && (e.includes(x) || e.includes(y)));
        let pos = self
            .bonds
            .iter()
            .position(|e| e.includes(x) && e.includes(y))
            .unwrap_or_else(|| {
                self.bonds.push(Bond {
                    a: x,
                    b: y,
                    score: 0,
                    label: String::new(),
                    since: tick,
                });
                self.bonds.len() - 1
            });
        let edge = &mut self.bonds[pos];
        let dispute = !kin
            && roll(self.land.seed, tick + 79) % 100
                < if close {
                    18
                } else if self.spring == 0 {
                    55
                } else {
                    38
                };
        edge.score = (edge.score + if dispute { -2 } else { 2 }).clamp(-8, 8);
        let title = if family {
            "家人"
        } else if kin {
            "师徒"
        } else if edge.score >= 6 && adults && (single || edge.label == "道侣") {
            "道侣"
        } else if edge.score >= 4 {
            "挚友"
        } else if edge.score >= 2 {
            "好友"
        } else if edge.score <= -4 {
            "宿敌"
        } else if edge.score < 0 {
            "对手"
        } else {
            "同门"
        };
        let changed = edge.label != title;
        if changed {
            edge.label = title.into();
            edge.since = tick;
        }
        let reason = if dispute {
            self.land.renown = (self.land.renown - 1).max(0);
            "为修行次序争执，地方声望减一"
        } else {
            for i in [a, b] {
                let l = &mut self.disciples[i].life;
                l.effort = (l.effort + 1).min(3);
                if l.stage < 7 && self.disciples[i].founded {
                    let l = &mut self.disciples[i].life;
                    l.merit = (l.merit + if title == "道侣" { 4 } else { 2 })
                        .min(cultivation::NEED[l.stage as usize]);
                }
            }
            "相约论道，共同研习心法"
        };
        if changed || tick.is_multiple_of(2400) {
            for (i, j) in [(a, b), (b, a)] {
                let name = &self.disciples[j].name;
                self.mark(
                    tick,
                    i,
                    self.land.coord(3),
                    format!("与{name}{reason}，如今是{title}。"),
                );
            }
        }
    }
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Household {
    pub founder: u32,
    pub name: String,
    pub generation: u32,
    pub predecessor: u32,
    pub previous: String,
    pub guardian: u32,
    pub elder: String,
}
impl Household {
    pub(super) fn successor(&self, d: &Disciple, partner: Option<&Disciple>) -> Self {
        Self {
            founder: if self.founder == 0 {
                d.life.uid
            } else {
                self.founder
            },
            name: if self.name.is_empty() {
                d.name.clone()
            } else {
                self.name.clone()
            },
            generation: self.generation.max(1) + 1,
            predecessor: d.life.uid,
            previous: d.name.clone(),
            guardian: partner.map_or(0, |p| p.life.uid),
            elder: partner.map_or_else(String::new, |p| p.name.clone()),
        }
    }
}
fn related(a: &Disciple, b: &Disciple) -> bool {
    let x = &a.life.house;
    let y = &b.life.house;
    (x.founder != 0 && x.founder == y.founder)
        || x.guardian == b.life.uid
        || y.guardian == a.life.uid
        || (x.guardian != 0 && x.guardian == y.guardian)
}
impl Qinglan {
    pub(super) fn successor_house(&self, index: usize) -> Household {
        let d = &self.disciples[index];
        let partner = self
            .bonds
            .iter()
            .find(|b| matches!(b.label.as_str(), "伴侣" | "道侣") && b.includes(d.life.uid))
            .and_then(|b| {
                self.disciples
                    .iter()
                    .find(|p| p.life.uid != d.life.uid && b.includes(p.life.uid))
            });
        d.life.house.successor(d, partner)
    }
    pub(super) fn team_bonus(&self) -> i32 {
        let Some(g) = self.guild.as_ref() else {
            return 0;
        };
        let mut value = 0;
        for (pos, &i) in g.party.iter().enumerate() {
            for &j in &g.party[..pos] {
                if let Some(b) = self.bonds.iter().find(|b| {
                    b.includes(self.disciples[i].life.uid) && b.includes(self.disciples[j].life.uid)
                }) {
                    value += match b.label.as_str() {
                        "伴侣" | "挚友" | "家人" => 2,
                        "宿敌" | "对手" => -2,
                        _ => 0,
                    };
                }
            }
        }
        value
    }
    pub(super) fn fellowship(&mut self, tick: u64, party: &[usize], success: bool) {
        let a = party[0];
        let b = party[if tick.is_multiple_of(40) { 1 } else { 2 }];
        let (l, r) = (&self.disciples[a], &self.disciples[b]);
        let (x, y) = (l.life.uid, r.life.uid);
        let mentor = l.life.mentor == y || r.life.mentor == x;
        let family = related(l, r);
        let single = !self.bonds.iter().any(|e| {
            e.label == "伴侣"
                && (e.includes(x) || e.includes(y))
                && !(e.includes(x) && e.includes(y))
        });
        let idx = self
            .bonds
            .iter()
            .position(|e| e.includes(x) && e.includes(y))
            .unwrap_or_else(|| {
                self.bonds.push(Bond {
                    a: x,
                    b: y,
                    label: String::new(),
                    score: 0,
                    since: tick,
                });
                self.bonds.len() - 1
            });
        let edge = &mut self.bonds[idx];
        let old = edge.score;
        edge.score = (old + if success { 2 } else { -2 }).clamp(-8, 8);
        let title = if family {
            "家人"
        } else if mentor {
            "师徒"
        } else if single && edge.score >= 6 && l.life.age >= 20 && r.life.age >= 20 {
            "伴侣"
        } else if edge.score >= 4 {
            "挚友"
        } else if edge.score >= 2 {
            "好友"
        } else if edge.score <= -4 {
            "宿敌"
        } else if edge.score < 0 {
            "对手"
        } else {
            "队友"
        };
        if edge.label == title {
            return;
        }
        edge.label = title.into();
        edge.since = tick;
        let why = if old < 0 && success {
            "在返程中冰释前嫌"
        } else if success {
            "携手完成委托"
        } else {
            "因委托失利发生争执"
        };
        for (i, j) in [(a, b), (b, a)] {
            self.mark(
                tick,
                i,
                self.land.coord(1),
                format!("与{}{why}，如今是{title}。", self.disciples[j].name),
            );
        }
    }
}
#[test]
fn partners_raise_a_successor_without_transferring_romance() {
    let mut r = crate::Save::new_campaign(418, true).state.regions.remove(0);
    for d in &mut r.disciples {
        d.life.age = 26
    }
    for t in 1..=4 {
        r.fellowship(t * 40, &[0, 1, 2], true)
    }
    assert_eq!(r.bonds[0].label, "伴侣");
    let h = r.successor_house(0);
    assert_eq!(h.guardian, 2);
    assert_eq!(h.predecessor, 1);
    r.forget(1);
    r.disciples[0].life.uid = 10;
    r.disciples[0].life.house = h;
    for t in 1..=4 {
        r.fellowship(t * 40, &[0, 1, 2], true)
    }
    assert_eq!(r.bonds[0].label, "家人");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_teachers_are_resolved_only_when_unique() {
        let mut r = Qinglan::generate(Land::new(12, 0, false));
        let teacher = r.disciples[0].name.clone();
        r.disciples[4].life.master = teacher.clone();
        r.migrate_society(0);
        assert_eq!(r.disciples[4].life.mentor, 1);
        r.disciples[1].name = teacher.clone();
        r.disciples[3].life.master = teacher;
        r.migrate_society(0);
        assert_eq!(r.disciples[3].life.mentor, 0);
    }
    #[test]
    fn succession_severs_bonds_and_transfers_office() {
        let mut r = Qinglan::generate(Land::new(7, 0, false));
        r.offices(0);
        let head = r
            .disciples
            .iter()
            .position(|d| d.life.uid == r.chief)
            .unwrap();
        let old = r.chief;
        r.meet(240, head, (head + 1) % 5);
        assert_eq!(r.bonds.len(), 1);
        assert_eq!(r.milestones.len(), 2);
        r.succession(head, 480, false);
        r.offices(480);
        assert!(r.bonds.is_empty());
        assert_ne!(old, r.chief);
        assert_eq!(
            r.disciples
                .iter()
                .filter(|d| d.life.office == "宗主")
                .count(),
            1
        );
        assert!(r.milestones.iter().any(|e| e.text.contains("接任")));
    }
}
