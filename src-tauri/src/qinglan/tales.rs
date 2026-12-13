use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tale {
    pub uid: u32,
    pub actor: String,
    pub topic: String,
    pub route: Option<usize>,
    pub start: u64,
    pub turns: Vec<(u64, String)>,
    pub finished: bool,
}
impl Tale {
    pub(super) fn begin(
        uid: u32,
        actor: &str,
        tick: u64,
        route: Option<usize>,
        topic: &str,
        text: &str,
    ) -> Self {
        Self {
            uid,
            actor: actor.into(),
            topic: topic.into(),
            route,
            start: tick,
            turns: vec![(tick, text.into())],
            finished: false,
        }
    }
    pub(super) fn step(&mut self, tick: u64, msg: &str, finished: bool) {
        if self.turns.len() >= 6 {
            self.turns.remove(1);
        }
        self.turns.push((tick, msg.into()));
        self.finished = finished
    }
}
pub(super) fn add(book: &mut VecDeque<Tale>, tale: Tale) {
    if book.len() >= 12 {
        if let Some(j) = book.iter().rposition(|t| t.finished) {
            book.remove(j);
        } else {
            book.pop_back();
        }
    }
    book.push_front(tale)
}
impl Qinglan {
    pub(super) fn end_tale(&mut self, uid: u32, tick: u64) {
        for t in &mut self.tales {
            if t.uid == uid && !t.finished {
                t.step(
                    tick,
                    if self.guild.is_some() {
                        "旅人退役，委托交还公会。"
                    } else {
                        "此人离去，未能亲自践约。"
                    },
                    true,
                )
            }
        }
    }
    pub(super) fn aftermath(&mut self, tick: u64, party: &[usize], quest: usize, won: bool) {
        if let Some(t) = self.tales.iter_mut().find(|t| !t.finished) {
            if let Some(&i) = party
                .iter()
                .find(|&&i| self.disciples[i].life.uid == t.uid && t.route == Some(quest))
            {
                let done = won || t.turns.len() >= 3;
                let description = if won {
                    "重返旧地，终于完成委托。公会追加两金酬劳。"
                } else if done {
                    "第三次重试仍未成功，公会撤回委托。"
                } else {
                    "再度遇挫，回城调整阵容。"
                };
                if won {
                    self.guild.as_mut().unwrap().gold += 2
                }
                let mates = party
                    .iter()
                    .filter(|&&j| j != i)
                    .map(|&j| self.disciples[j].name.as_str())
                    .collect::<Vec<_>>()
                    .join("、");
                t.step(tick, &format!("与{mates}同行。{description}"), done);
                let text = format!("再赴「{}」 · {description}", t.topic);
                self.mark(tick, i, self.land.coord(5), text)
            }
        } else if !won && quest < 5 {
            let i = party[0];
            let d = &self.disciples[i];
            let text = format!(
                "与{}、{}失手，决定整备后再试。",
                self.disciples[party[1]].name, self.disciples[party[2]].name
            );
            let title = crate::guild::QUESTS[quest].0;
            add(
                &mut self.tales,
                Tale::begin(d.life.uid, &d.name, tick, Some(quest), title, &text),
            );
            self.mark(tick, i, self.land.coord(5), format!("「{title}」{text}"))
        }
    }
    pub(super) fn retry(&self, tick: u64) -> Option<(usize, usize)> {
        let t = self.tales.iter().find(|t| !t.finished)?;
        if tick < t.turns.last()?.0 + 40 {
            return None;
        }
        let i = self.disciples.iter().position(|d| d.life.uid == t.uid)?;
        Some((t.route?, i))
    }
}
#[test]
fn retries_have_an_owner_and_a_real_outcome() {
    let mut w = crate::Save::new_campaign(91, true);
    let r = &mut w.state.regions[0];
    r.aftermath(20, &[1, 2, 3], 0, false);
    assert_eq!(r.retry(40), None);
    assert_eq!(r.retry(60), Some((0, 1)));
    r.aftermath(80, &[0, 2, 3], 0, true);
    assert!(!r.tales[0].finished);
    let gold = r.guild.as_ref().unwrap().gold;
    r.aftermath(100, &[1, 4, 6], 0, true);
    assert_eq!(r.guild.as_ref().unwrap().gold, gold + 2);
    assert!(r.tales[0].finished);
    assert_eq!(r.retry(140), None);
}
#[test]
fn long_tales_are_bounded_and_reload() {
    for star in [false, true] {
        let mut w = crate::Save::new_campaign(102, star);
        for _ in 0..9600 {
            w.advance()
        }
        assert!(w.state.regions.iter().all(|r| r.tales.len() <= 12));
        assert!(w
            .state
            .regions
            .iter()
            .any(|r| r.tales.iter().any(|t| t.finished && t.turns.len() > 1)));
        assert_eq!(
            crate::store::decode(&serde_json::to_string(&w).unwrap(), 102).unwrap(),
            w
        )
    }
}
