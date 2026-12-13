//! Presentation only. The game clock, RNG and saved world never depend on the desktop.
use crate::Save;
use serde::Serialize;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Serialize, Debug)]
pub struct Bulletin {
    pub source: String,
    pub region: usize,
    pub uid: Option<u32>,
    pub kind: &'static str,
    pub tick: u64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Serialize, serde::Deserialize)]
pub enum Cue {
    传承,
    兼修,
    进阶,
    筑基,
    立派,
    自立,
    灵灾,
    兽患,
    龙盟,
    破境,
    离散,
    新航路,
    天劫,
}
impl super::Qinglan {
    // Tag the exact event when the rule fires, independent of its localized text.
    pub(super) fn highlight(&mut self, cue: Cue) {
        if let Some(event) = self.milestones.front_mut() {
            event.cue = Some(cue)
        }
    }
}
#[derive(Clone, PartialEq, Serialize, Debug)]
pub struct Closeup {
    pub cue: Cue,
    pub uid: Option<u32>,
    pub x: i32,
    #[serde(skip)]
    home: usize,
    #[serde(skip)]
    era: u32,
}

impl Air {
    fn direct(&mut self, save: &Save, region: &mut usize, elapsed: Duration, live: bool) -> bool {
        self.cooldown = self.cooldown.saturating_sub(elapsed);
        if let Some(ref cut) = self.closeup {
            self.hold = self.hold.saturating_sub(elapsed);
            if !self.hold.is_zero() && save.state.regions[*region].land.era == cut.era {
                return true;
            }
            *region = cut.home;
            self.closeup = None;
            self.story = None;
            self.checked = false;
            return false;
        }
        if !live
            || !self.cooldown.is_zero()
            || (save.state.fantasy() && !save.tick.is_multiple_of(20))
        {
            return false;
        }
        // Only the newest entries from this tick can trigger a cut. No playback after loading or jumping years.
        let mut best = None;
        let mut priority = None;
        for (i, r) in save.state.regions.iter().enumerate() {
            for e in r.milestones.iter().take_while(|e| e.tick == save.tick) {
                let Some(cue) = e.cue else { continue };
                let watched = e.uid != 0
                    && save
                        .state
                        .watches
                        .iter()
                        .any(|w| w.region == i && w.uid == e.uid);
                let score = Some((watched, cue));
                if score > priority {
                    priority = score;
                    best = Some((i, e, cue))
                }
            }
        }
        let Some((i, event, cue)) = best else {
            return false;
        };
        let r = &save.state.regions[i];
        let uid = (event.uid != 0).then_some(event.uid);
        let x = if cue == Cue::兽患 {
            r.land.coord(5)
        } else {
            event.site
        };
        self.closeup = Some(Closeup {
            cue,
            uid,
            x,
            home: *region,
            era: r.land.era,
        });
        *region = i;
        self.hold = Duration::from_secs(9);
        self.cooldown = Duration::from_secs(42);
        let text = if uid.is_some() {
            format!("{} · {}", event.actor, event.text)
        } else {
            event.text.clone()
        };
        self.seen.push_front((r.land.name.clone(), text.clone()));
        self.seen.truncate(18);
        self.story = Some(Bulletin {
            source: r.land.name.clone(),
            region: i,
            uid,
            kind: "现场",
            tick: save.tick,
            text,
        });
        true
    }
}
#[derive(Clone, PartialEq, Default)]
pub struct Air {
    pub story: Option<Bulletin>,
    seen: VecDeque<(String, String)>,
    last: Option<Instant>,
    pub closeup: Option<Closeup>,
    hold: Duration,
    cooldown: Duration,
    previous_tick: Option<u64>,
    checked: bool,
    shot: Duration,
    news: Duration,
    phase: usize,
    lap: usize,
}
impl Air {
    pub fn site(&self, save: &Save, region: usize) -> Option<usize> {
        if self.closeup.is_some() || self.phase == 0 {
            return None;
        }
        let n = save.state.regions[region].land.sites.len();
        if n == 0 {
            return None;
        }
        let i = (region + self.lap) % n;
        Some(if self.phase == 1 {
            i
        } else {
            (i + n.div_ceil(2)) % n
        })
    }
    pub fn suspend(&mut self) {
        self.last = None;
        self.previous_tick = None
    }
    pub fn run(
        &mut self,
        now: Instant,
        save: &Save,
        region: &mut usize,
        preferences: &crate::Preferences,
    ) {
        let elapsed = self
            .last
            .replace(now)
            .map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
        let live = self
            .previous_tick
            .replace(save.tick)
            .is_some_and(|previous| previous + 1 == save.tick);
        if preferences.tour {
            if preferences.highlights && self.direct(save, region, elapsed, live) {
                return;
            }
            self.shot += elapsed;
            if self.shot.as_secs() >= preferences.dwell {
                self.shot = Duration::ZERO;
                self.phase = (self.phase + 1) % 3;
                if self.phase == 0 {
                    *region = (*region + 1) % save.state.regions.len();
                    if *region == 0 {
                        self.lap += 1
                    }
                }
            }
        }
        if !preferences.broadcast {
            return;
        }
        self.news += elapsed;
        if self.checked && self.news.as_secs() < 9 {
            return;
        }
        self.news = Duration::ZERO;
        self.checked = true;
        let item = self.pick(save, *region);
        if let Some(ref b) = item {
            self.seen.push_front((b.source.clone(), b.text.clone()));
            self.seen.truncate(18);
        }
        self.story = item;
    }
    fn pick(&self, save: &Save, area: usize) -> Option<Bulletin> {
        let world = &save.state;
        let mut best = None;
        let mut score = 0;
        let mut candidate = |i: usize,
                             tick: u64,
                             weight: u64,
                             kind: &'static str,
                             person: (&str, u32),
                             line: &str| {
            let (actor, uid) = person;
            let age = save.tick.saturating_sub(tick);
            let Some(region) = world.regions.get(i) else {
                return;
            };
            let source = &region.land.name;
            if age > 180 || line.is_empty() {
                return;
            }
            let priority = weight + 180 - age + if area == i { 12 } else { 0 };
            if priority <= score {
                return;
            }
            let text = if actor.is_empty() || line.starts_with(actor) {
                line.to_owned()
            } else {
                format!("{actor} · {line}")
            };
            if self.seen.iter().any(|(s, t)| s == source && t == &text) {
                return;
            }
            score = priority;
            best = Some(Bulletin {
                source: source.clone(),
                region: i,
                uid: (uid != 0).then_some(uid),
                kind,
                tick,
                text,
            });
        };
        for w in &world.watches {
            for e in w.entries.iter().take(2) {
                candidate(w.region, e.tick, 130, "牵挂", (&w.name, w.uid), &e.text);
            }
        }
        for e in world.history.iter().take(8) {
            candidate(
                e.region,
                e.tick,
                85,
                if world.fantasy() { "大陆" } else { "山河" },
                ("", 0),
                &e.text,
            );
        }
        for (i, r) in world.regions.iter().enumerate() {
            if let Some(tale) = r.tales.iter().find(|t| {
                t.finished
                    && t.turns
                        .last()
                        .is_some_and(|e| save.tick.saturating_sub(e.0) <= 180)
            }) {
                if let Some((at, line)) = tale.turns.last() {
                    candidate(
                        i,
                        *at,
                        89,
                        "后续",
                        (&tale.actor, tale.uid),
                        &format!("{} · {line}", tale.topic),
                    );
                }
            }
            for e in r
                .milestones
                .iter()
                .take(5)
                .filter(|e| !e.actor.is_empty() && e.uid != 0)
            {
                candidate(i, e.tick, 65, "人物", (&e.actor, e.uid), &e.text);
            }
        }
        for e in world.notices.iter().take(16) {
            candidate(e.region, e.tick, 32, "快讯", ("", 0), &e.text);
        }
        let local = &world.regions[area];
        if !world.fantasy() {
            for e in local.events.iter().take(5) {
                candidate(area, e.tick, 1, "日常", (&e.actor, e.uid), &e.text);
            }
        }
        // On a new world show a real activity until its first event arrives.
        best.or_else(|| {
            let d = local.disciples.iter().find(|d| !d.reason.is_empty())?;
            let text = format!("{} · {}", d.name, d.reason);
            if self
                .seen
                .iter()
                .any(|(s, t)| s == &local.land.name && t == &text)
            {
                return None;
            }
            Some(Bulletin {
                source: local.land.name.clone(),
                region: area,
                uid: Some(d.life.uid),
                kind: "此刻",
                tick: save.tick,
                text,
            })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn natural_cutaways_for_both_worlds_resume_same_tour() {
        for fantasy in [false, true] {
            let mut w = Save::new_campaign(7102, fantasy);
            let mut director = Air::default();
            let p = crate::Preferences::default();
            let mut area = 4;
            let start = Instant::now();
            for _ in 0..24000 {
                director.run(start, &w, &mut area, &p);
                if director.closeup.is_some() {
                    break;
                }
                w.advance();
            }
            let b = director.story.as_ref().unwrap();
            assert_eq!(b.kind, "现场");
            assert_eq!(b.region, area);
            assert_eq!(b.tick, w.tick);
            let snapshot = serde_json::to_string(&w).unwrap();
            assert_eq!(crate::store::decode(&snapshot, 7102).unwrap(), w);
            let mut loaded = Air::default();
            loaded.run(start, &w, &mut area, &p);
            assert!(loaded.closeup.is_none());
            director.run(start + Duration::from_secs(8), &w, &mut area, &p);
            assert!(director.closeup.is_some());
            director.run(start + Duration::from_secs(9), &w, &mut area, &p);
            assert_eq!(area, 4);
            assert!(director.closeup.is_none());
            assert_eq!(serde_json::to_string(&w).unwrap(), snapshot);
        }
    }
    #[test]
    fn manual_camera_and_hidden_ticks_never_jump() {
        let mut w = Save::new_campaign(7102, false);
        let mut a = Air::default();
        let mut area = 0;
        let mut p = crate::Preferences::default();
        let now = Instant::now();
        for i in 0..5 {
            w.advance();
            let r = &mut w.state.regions[3];
            r.mark(w.tick, 0, 160, "试炼".into());
            r.highlight(Cue::破境);
            p.highlights = i != 1;
            p.tour = i != 2;
            if i == 3 {
                a.suspend()
            }
            a.run(now, &w, &mut area, &p);
            assert_eq!(area, if i == 4 { 3 } else { 0 });
        }
        for i in 1..=42 {
            w.advance();
            let r = &mut w.state.regions[2];
            r.mark(w.tick, 0, 190, "试炼".into());
            r.highlight(Cue::破境);
            a.run(now + Duration::from_secs(i), &w, &mut area, &p);
            if i < 42 {
                assert_ne!(area, 2)
            } else {
                assert_eq!(area, 2)
            }
        }
    }
    #[test]
    fn tour_uses_wall_time_and_yields_to_manual_control() {
        let w = Save::new_campaign(7102, true);
        let mut a = Air::default();
        let mut region = 0;
        let p = crate::Preferences::default();
        let mut now = Instant::now();
        a.run(now, &w, &mut region, &p);
        assert!(a.story.is_some());
        assert_eq!(a.site(&w, region), None);
        let mut sites = vec![];
        for _ in 0..2 {
            now += Duration::from_secs(p.dwell);
            a.run(now, &w, &mut region, &p);
            sites.push(a.site(&w, region).unwrap());
        }
        assert_ne!(sites[0], sites[1]);
        a.suspend();
        now += Duration::from_secs(600);
        a.run(now, &w, &mut region, &p);
        assert_eq!(region, 0);
        a.run(now + Duration::from_secs(p.dwell), &w, &mut region, &p);
        assert_eq!(region, 1);
        assert_eq!(a.site(&w, region), None);
        assert_eq!(w.tick, 0);
    }
    #[test]
    fn watch_beats_news_and_repeats_are_suppressed() {
        let mut w = Save::new_campaign(7102, false);
        w.state.watch(0, 1, 0).unwrap();
        w.state.watches[0].entries.push_front(crate::atlas::Notice {
            region: 0,
            tick: 0,
            text: "得遇良师".into(),
        });
        w.state.note(0, 1, "远行".into());
        let mut a = Air::default();
        let mut region = 1;
        let p = crate::Preferences::default();
        let now = Instant::now();
        a.run(now, &w, &mut region, &p);
        assert_eq!(a.story.as_ref().unwrap().kind, "牵挂");
        assert_eq!(a.pick(&w, 1).unwrap().text, "远行");
    }
}
