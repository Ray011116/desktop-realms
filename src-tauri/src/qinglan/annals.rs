use super::*;
use crate::atlas::Realm;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    region: usize,
    uid: u32,
    name: String,
    age: u32,
    office: String,
    home: String,
    house: society::Household,
    master: String,
    mentor: u32,
    relic: String,
    wishes: u32,
    events: Vec<(u64, String)>,
    end: Option<(u64, String)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Issue {
    year: u64,
    population: u64,
    settlements: usize,
    alliances: usize,
    departures: usize,
    lines: Vec<(usize, String, String)>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
pub struct Almanac {
    pub issues: VecDeque<Issue>,
    pub retired: VecDeque<Profile>,
}
#[derive(Serialize)]
pub struct Archive {
    people: Vec<Profile>,
    issues: VecDeque<Issue>,
}
impl Qinglan {
    fn portrait(&self, index: usize, d: &Disciple) -> Profile {
        let life = &d.life;
        let office = if self.guild.is_some() {
            life.office.clone()
        } else {
            let rank = if d.founded {
                cultivation::RANKS[life.stage as usize].to_owned()
            } else {
                format!("炼气{}层", d.level)
            };
            format!("{} · {rank}", life.office)
        };
        let mut events = self
            .milestones
            .iter()
            .filter(|m| m.uid == life.uid)
            .take(9)
            .map(|e| (e.tick, e.text.clone()))
            .collect::<Vec<_>>();
        for t in self.tales.iter().filter(|t| t.uid == life.uid).take(2) {
            for (at, line) in &t.turns {
                events.push((*at, format!("{} · {line}", t.topic)))
            }
        }
        events.sort_by_key(|(t, _)| *t);
        events.dedup();
        Profile {
            region: index,
            uid: life.uid,
            name: d.name.clone(),
            age: life.age,
            office,
            home: self.land.name.clone(),
            house: life.house.clone(),
            master: life.master.clone(),
            mentor: life.mentor,
            relic: life.relic.clone(),
            wishes: life.wish.fulfilled,
            events,
            end: None,
        }
    }
}
impl Realm {
    pub fn archive(&self, region: usize) -> Option<Archive> {
        let r = self.regions.get(region)?;
        let mut people = r
            .disciples
            .iter()
            .map(|d| r.portrait(region, d))
            .collect::<Vec<_>>();
        people.extend(
            self.book
                .retired
                .iter()
                .filter(|p| p.region == region)
                .cloned(),
        );
        Some(Archive {
            people,
            issues: self.book.issues.clone(),
        })
    }
    // Capture outgoing identities before the calendar replaces a seat. Never use an array index as identity.
    pub fn before_year(&self) -> Vec<Profile> {
        let mut previous = vec![];
        for (i, r) in self.regions.iter().enumerate() {
            for (j, d) in r.disciples.iter().enumerate() {
                let outgoing = if let Some(g) = &r.guild {
                    d.life.age + 1 >= g.members[j].retires
                } else {
                    let span = if d.founded {
                        cultivation::SPAN[d.life.stage as usize]
                    } else {
                        85 + 2 * u32::from(d.life.talent)
                    };
                    r.land.lean >= 2
                        || (span != 0 && d.life.age + 1 >= span)
                        || d.life.stage >= 4 && (d.life.years + 1).is_multiple_of(500)
                };
                if outgoing {
                    previous.push(r.portrait(i, d))
                }
            }
        }
        previous
    }
    pub fn annual(&mut self, tick: u64, before: Vec<Profile>) {
        let mut departures = 0;
        for mut p in before {
            let r = &self.regions[p.region];
            if r.disciples.iter().any(|d| d.life.uid == p.uid) {
                continue;
            }
            let outcome = if let Some(g) = &r.guild {
                g.alumni
                    .iter()
                    .find(|a| a.uid == p.uid)
                    .map(|a| format!("退役，手札交给{}。", a.heir))
            } else {
                r.departure(p.uid)
            };
            p.age += 1;
            p.end = Some((
                tick,
                outcome.unwrap_or_else(|| "山门离散，去向未明。".into()),
            ));
            self.book.retired.push_front(p);
            departures += 1;
        }
        self.book.retired.truncate(96);
        let mut lines = vec![];
        for (i, r) in self.regions.iter().enumerate() {
            let major = self
                .history
                .iter()
                .take_while(|e| e.tick > tick - 240)
                .find(|e| e.region == i);
            let hero = r
                .milestones
                .iter()
                .take_while(|e| e.tick > tick - 240)
                .filter(|e| e.uid != 0)
                .max_by_key(|e| e.cue);
            let line = if let Some(e) = major {
                e.text.clone()
            } else if let Some(e) = hero {
                format!("{} · {}", e.actor, e.text)
            } else if let Some((_, msg)) = r.market.log.front().filter(|(at, _)| *at > tick - 240) {
                msg.clone()
            } else {
                continue;
            };
            lines.push((i, r.land.name.clone(), line))
        }
        let issue = Issue {
            year: tick / 240,
            settlements: self.regions.iter().filter(|r| !r.land.dormant()).count(),
            population: self
                .regions
                .iter()
                .map(|r| u64::from(r.land.population))
                .sum(),
            alliances: self
                .regions
                .iter()
                .filter(|r| r.banner.leader.is_some())
                .count(),
            departures,
            lines,
        };
        self.book.issues.push_front(issue);
        self.book.issues.truncate(12)
    }
}
#[test]
fn archive_preserves_old_people_and_bounded_issues() {
    for star in [true, false] {
        let mut w = crate::Save::new_campaign(7102, star);
        for _ in 0..240 * 180 {
            w.advance()
        }
        assert_eq!(w.state.book.issues.len(), 12);
        assert_eq!(w.state.book.issues[0].year, 180);
        assert!(!w.state.book.retired.is_empty() && w.state.book.retired.len() <= 96);
        for p in &w.state.book.retired {
            assert!(p.end.is_some());
            assert!(!w.state.regions[p.region]
                .disciples
                .iter()
                .any(|d| d.life.uid == p.uid));
        }
        let r = crate::store::decode(&serde_json::to_string(&w).unwrap(), 7102).unwrap();
        assert_eq!(w.state.book, r.state.book)
    }
}
