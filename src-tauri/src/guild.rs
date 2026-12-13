use crate::world::Rules;
use serde::{Deserialize, Serialize};

pub const RACES: [&str; 9] = [
    "人类",
    "精灵",
    "半精灵",
    "矮人",
    "半身人",
    "吸血鬼",
    "兽人",
    "龙人",
    "人类",
];
pub const NAMES: [&str; 9] = [
    "诺兰", "艾蕾", "织月", "布铎", "荠麦", "夜弥", "阿狄", "霜角", "千草",
];
pub const JOBS: [&str; 6] = ["战士", "僧侣", "魔法师", "盗贼", "吟游诗人", "舞者"];
pub const ADVANCED: [&str; 6] = [
    "守誓骑士",
    "巡礼祭司",
    "星术师",
    "寻迹人",
    "史诗歌者",
    "祈舞师",
];
pub const QUESTS: [(&str, usize, usize); 9] = [
    ("北境 · 护送越冬商队", 0, 1),
    ("白塔 · 修复失落的结界", 2, 4),
    ("迷宫 · 寻回失踪的测绘师", 3, 2),
    ("花都 · 重启祭典", 4, 5),
    ("苔原 · 引走迁徙的魔兽", 1, 3),
    ("龙岭 · 向古龙求取通行誓约", 5, 0),
    ("云海 · 为失航的浮空船引路", 2, 5),
    ("金枝岛 · 破译林中歌谣", 3, 4),
    ("星门 · 接引返乡龙群", 1, 0),
];
pub const SECOND_PATH: [&str; 6] = [
    "风行卫士",
    "圣泉医师",
    "契灵师",
    "遗迹学者",
    "唤潮诗人",
    "幻灯舞者",
];
pub const RETIRE: [u32; 9] = [72, 216, 121, 142, 86, 280, 68, 164, 72];
pub const GIFTS: [&str; 9] = [
    "应变", "森语", "共鸣", "巧匠", "寻路", "夜视", "坚韧", "龙语", "应变",
];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Veteran {
    pub uid: u32,
    pub name: String,
    pub years: u32,
    pub job: String,
    pub runs: u32,
    pub heir: String,
    pub tick: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Member {
    #[serde(default)]
    pub branch: bool,
    #[serde(default)]
    pub retires: u32,
    #[serde(default)]
    pub gift: String,
    pub primary: usize,
    pub second: Option<usize>,
    pub experience: u32,
    pub fatigue: u32,
    pub runs: u32,
    pub mentor: Option<usize>,
}
impl Member {
    pub fn rookie(i: usize, primary: usize) -> Self {
        Self {
            primary,
            branch: false,
            retires: RETIRE[i],
            gift: GIFTS[i].into(),
            second: None,
            experience: 0,
            fatigue: 0,
            runs: 0,
            mentor: None,
        }
    }
    pub fn job(&self) -> &'static str {
        if self.experience < 18 {
            JOBS[self.primary]
        } else if self.branch {
            SECOND_PATH[self.primary]
        } else {
            ADVANCED[self.primary]
        }
    }
    fn covers(&self, class: usize) -> bool {
        self.primary == class || self.second == Some(class)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Guild {
    #[serde(default)]
    pub social: i32,
    #[serde(default)]
    pub danger: u32,
    #[serde(default)]
    pub bonus: u32,
    #[serde(default)]
    pub focus: u8,
    #[serde(default)]
    pub omen: bool,
    #[serde(default)]
    pub pairs: [[u8; 9]; 9],
    #[serde(default)]
    pub alumni: std::collections::VecDeque<Veteran>,
    pub names: Vec<String>,
    pub odds: u32,
    pub rng: u32,
    pub members: Vec<Member>,
    pub gold: u32,
    pub renown: u32,
    pub party: Vec<usize>,
    pub quest: usize,
    pub success: bool,
    pub reason: String,
    pub changes: Vec<String>,
    pub pacts: u32,
}
impl Default for Guild {
    fn default() -> Self {
        Self::new(7102)
    }
}
impl Guild {
    pub fn new(seed: u32) -> Self {
        Self {
            danger: 0,
            social: 0,
            bonus: 0,
            focus: 0,
            omen: false,
            pairs: [[0; 9]; 9],
            alumni: Default::default(),
            names: NAMES.iter().map(|s| s.to_string()).collect(),
            odds: 0,
            rng: seed,
            members: (0..9)
                .map(|i| Member::rookie(i, (i + seed as usize) % 6))
                .collect(),
            gold: 14,
            renown: 0,
            party: vec![],
            quest: 0,
            success: false,
            reason: String::new(),
            changes: vec![],
            pacts: 0,
        }
    }
    fn draw(&mut self, max: u32) -> u32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) % max
    }
    fn preference(&self, i: usize) -> u32 {
        // Different peoples know different routes. Both humans share a homeland.
        u32::from([0, 1, 3, 2, 2, 1, 4, 5, 0][i] == self.quest || (self.quest > 5 && i == 7))
    }
}
impl Rules for Guild {
    const ID: &'static str = "guild-study";
    const VERSION: u32 = 1;
    fn advance(&mut self, week: u64) {
        self.prepare(week);
        self.finish();
    }
}
impl Guild {
    pub fn prepare(&mut self, week: u64) {
        self.volunteer(week, &[usize::MAX; 9], &[0; 9], None)
    }
    pub fn volunteer(
        &mut self,
        week: u64,
        interests: &[usize; 9],
        drive: &[u32; 9],
        retry: Option<(usize, usize)>,
    ) {
        let retry = retry.filter(|&(q, i)| {
            q < 5 && i < 9 && !self.omen && !week.is_multiple_of(6) && (self.danger < 7 || q == 4)
        });
        self.party.clear();
        self.changes.clear();
        for (i, m) in self.members.iter_mut().enumerate() {
            m.fatigue = m.fatigue.saturating_sub(if i == 6 { 2 } else { 1 })
        }
        self.quest = if let Some((q, _)) = retry {
            q
        } else if self.omen {
            self.omen = false;
            if self.pacts < 5 {
                5
            } else {
                6 + self.draw(3) as usize
            }
        } else if self.danger >= 7 && !week.is_multiple_of(6) {
            4
        } else if self.pacts == 5 && week.is_multiple_of(3) {
            6 + self.draw(3) as usize
        } else if self.renown >= 8 && week.is_multiple_of(6) {
            5
        } else {
            self.draw(5) as usize
        };
        let (_, first, second) = QUESTS[self.quest];
        for slot in [Some(first), Some(second), None] {
            let mut candidates = vec![];
            for i in 0..9 {
                if self.party.contains(&i) {
                    continue;
                }
                let roll = self.draw(12)
                    + if retry.is_some_and(|(_, lead)| i == lead) {
                        100
                    } else {
                        0
                    };
                let m = &self.members[i];
                let score =
                    roll + if interests[i] == self.quest {
                        drive[i]
                    } else {
                        0
                    } + 15 * u32::from(slot.is_some_and(|c| m.covers(c)))
                        + self.preference(i) * 5
                        + self
                            .party
                            .iter()
                            .map(|&j| u32::from(self.pairs[i][j] >= 3))
                            .sum::<u32>()
                        + if self.focus == 2 && m.experience < 18 {
                            10
                        } else {
                            0
                        }
                        + 20
                        - m.fatigue.min(4) * if self.focus == 1 { 5 } else { 3 };
                candidates.push((score, i));
            }
            self.party.push(candidates.into_iter().max().unwrap().1);
        }
    }
    pub fn finish(&mut self) {
        let (_, first, second) = QUESTS[self.quest];
        let knows = |class| self.party.iter().any(|&i| self.members[i].covers(class));
        let skills = u32::from(knows(first)) + u32::from(knows(second));
        let local = self.party.iter().map(|&i| self.preference(i)).sum::<u32>();
        let veteran = self
            .party
            .iter()
            .filter(|&&i| self.members[i].experience >= 18)
            .count() as u32;
        let tired = self
            .party
            .iter()
            .filter(|&&i| self.members[i].fatigue >= 2)
            .count() as u32;
        let budget = if self.focus == 3 { 5 } else { 3 };
        let supply = budget.min(self.gold);
        let difficulty = match self.quest {
            5 => 77,
            6.. => 88,
            _ => 52,
        };
        let mut teamwork = 0;
        for (pos, &i) in self.party.iter().enumerate() {
            for &j in &self.party[..pos] {
                if self.pairs[i][j] >= 3 {
                    teamwork += 2
                }
                self.pairs[i][j] = self.pairs[i][j].saturating_add(1);
                self.pairs[j][i] = self.pairs[i][j];
            }
        }
        let aptitude = self
            .party
            .iter()
            .map(|&i| match i {
                0 | 8 if skills < 2 => 4,
                1 if self.quest == 1 || self.quest == 7 => 6,
                2 if self.members[i].second.is_some() => 4,
                3 if supply > 0 => 3,
                4 if self.quest == 2 || self.quest >= 6 => 5,
                5 if self.quest == 2 || self.quest == 4 => 6,
                7 if self.quest >= 5 => 6,
                _ => 0,
            })
            .sum::<u32>();
        let odds = (52
            + self.bonus
            + skills * 25
            + local * 9
            + veteran * 5
            + supply * 4
            + self.pacts.min(5)
            + teamwork
            + aptitude)
            .saturating_sub(difficulty + tired * 7 + self.danger * 2)
            .saturating_add_signed(self.social)
            .clamp(12, 95);
        self.odds = odds;
        self.success = self.draw(100) < odds;
        let reward = if self.success {
            if self.quest >= 5 {
                12
            } else {
                6
            }
        } else {
            1
        };
        self.gold = self.gold - supply + reward;
        self.reason=format!("{}、{} · 胜任 {skills}/2 · 熟悉当地 {local} 人 · 疲惫 {tired} 人 · 成功率 {odds}% · 补给 −{supply} / 收入 +{reward}",JOBS[first],JOBS[second]);
        self.reason.push_str(&format!(
            " · 城镇 +{} / 兽患 −{}",
            self.bonus,
            self.danger * 2
        ));
        self.reason.push_str(&format!(
            " · 羁绊 +{teamwork} / 天赋 +{aptitude} / 交情 {:+}",
            self.social
        ));
        if self.success {
            self.renown += 1;
            if self.quest == 5 {
                self.pacts += 1;
                self.changes.push(
                    [
                        "古龙许下第一重誓约，开放山口。",
                        "云桥连通两岸，远行难度降低。",
                        "龙群传授辨风术，领航更稳。",
                        "古龙赠予星图，航路渐明。",
                        "五重誓约齐备，云海、金枝岛和星门开放。",
                    ][self.pacts as usize - 1]
                        .into(),
                )
            }
        } else {
            self.renown = self.renown.saturating_sub(1)
        }
        let before = self.members.clone();
        for &i in &self.party {
            let tutor = self.party.iter().copied().find(|&j| {
                self.members[j].primary != self.members[i].primary && before[j].experience >= 8
            });
            let lesson = tutor.map(|j| self.members[j].primary);
            let m = &mut self.members[i];
            let was = m.experience;
            m.experience += if self.success { 3 } else { 1 };
            m.runs += 1;
            m.fatigue = (m.fatigue + if self.success { 2 } else { 3 }).min(5);
            if was < 18 && m.experience >= 18 {
                m.branch = (self.quest + i + m.primary) % 2 == 1;
                self.changes.push(format!(
                    "{}由{}转职为{}。",
                    self.names[i],
                    JOBS[m.primary],
                    m.job()
                ));
            }
            if was >= 18 && m.second.is_none() && self.gold >= 5 {
                if let (Some(j), Some(c)) = (tutor, lesson) {
                    self.gold -= 5;
                    m.second = Some(c);
                    m.mentor = Some(j);
                    self.changes.push(format!(
                        "{}向{}学习，兼修{}，公会支付五金。",
                        self.names[i], self.names[j], JOBS[c]
                    ));
                }
            }
        }
    }
}
