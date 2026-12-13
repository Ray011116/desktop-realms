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

#[derive(Clone, PartialEq, Default)]
pub struct Air {
    pub story: Option<Bulletin>,
    seen: VecDeque<(String, String)>,
    last: Option<Instant>,
    checked: bool,
    shot: Duration,
    news: Duration,
    phase: usize,
    lap: usize,
}
impl Air {
    pub fn site(&self, save: &Save, region: usize) -> Option<usize> {
        if self.phase == 0 {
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
        self.last = None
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
        if preferences.tour {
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
